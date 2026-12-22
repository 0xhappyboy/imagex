use super::shader::FILTER_SHADER;
use super::types::{GpuFilterParams, GpuPixel};
use crate::ImagexResult;
use wgpu::util::DeviceExt;
const MAX_BATCH_PIXELS: usize = 8_000_000; // ~128MB / 16 bytes per pixel
pub struct GpuContext {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}
impl GpuContext {
    pub fn new() -> Option<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, flags: wgpu::InstanceFlags::default(), memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(), backend_options: wgpu::BackendOptions::default(), display: None });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: None, force_fallback_adapter: false, apply_limit_buckets: false })).ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("imagex-filter-device"), required_features: wgpu::Features::empty(), required_limits: wgpu::Limits::default(), memory_hints: wgpu::MemoryHints::Performance, default_queue: wgpu::QueueDescriptor { label: Some("imagex-filter-queue") }, experimental_features: wgpu::ExperimentalFeatures::disabled(), trace: wgpu::Trace::Off })).ok()?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("imagex-filter-shader"), source: wgpu::ShaderSource::Wgsl(FILTER_SHADER.into()) });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("imagex-filter-bind-group-layout"), entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }, count: None }, wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: false }, has_dynamic_offset: false, min_binding_size: None }, count: None }, wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }] });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("imagex-filter-pipeline-layout"), bind_group_layouts: &[Some(&bind_group_layout)], immediate_size: 0 });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("imagex-filter-pipeline"), layout: Some(&pipeline_layout), module: &shader, entry_point: Some("main"), compilation_options: wgpu::PipelineCompilationOptions::default(), cache: None });
        Some(Self { device, queue, pipeline, bind_group_layout })
    }
    pub fn process(&self, input: &[GpuPixel], params: &GpuFilterParams) -> ImagexResult<Vec<GpuPixel>> {
        let total_pixels = input.len();
        let mut output = Vec::with_capacity(total_pixels);
        // Process in batches to stay within GPU buffer limits
        for chunk in input.chunks(MAX_BATCH_PIXELS) {
            let chunk_output = self.process_batch(chunk, params)?;
            output.extend_from_slice(&chunk_output);
        }
        Ok(output)
    }
    fn process_batch(&self, input: &[GpuPixel], params: &GpuFilterParams) -> ImagexResult<Vec<GpuPixel>> {
        let input_bytes = bytemuck::cast_slice(input);
        let buffer_size = (input.len() * std::mem::size_of::<GpuPixel>()) as u64;
        let input_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("filter-input"), contents: input_bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST });
        let output_buffer = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("filter-output"), size: buffer_size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let params_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("filter-params"), contents: bytemuck::cast_slice(&[*params]), usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST });
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("filter-bind-group"), layout: &self.bind_group_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: input_buffer.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: output_buffer.as_entire_binding() }, wgpu::BindGroupEntry { binding: 2, resource: params_buffer.as_entire_binding() }] });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("filter-encoder") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("filter-pass"), timestamp_writes: None });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            let workgroups = (input.len() as u32 + 255) / 256;
            pass.dispatch_workgroups(workgroups, 1, 1);
        }
        let staging_buffer = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("filter-staging"), size: buffer_size, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, buffer_size);
        self.queue.submit(Some(encoder.finish()));
        let slice = staging_buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        let _ = self.device.poll(wgpu::PollType::Wait { submission_index: self.queue.submit([]), timeout: None });
        rx.recv().map_err(|e| crate::ImagexError::unsupported(format!("GPU channel error: {}", e)))?.map_err(|e| crate::ImagexError::unsupported(format!("GPU map error: {:?}", e)))?;
        let data = slice.get_mapped_range().map_err(|e| crate::ImagexError::unsupported(format!("GPU map range error: {:?}", e)))?;
        let output: Vec<GpuPixel> = bytemuck::cast_slice(&data).to_vec();
        drop(data);
        Ok(output)
    }
}
