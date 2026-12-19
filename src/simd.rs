//! SIMD optimized pixel operations for x86_64.
#![allow(clippy::missing_safety_doc)]
use std::arch::x86_64::*;
/// Adjusts brightness by adding delta to each channel.
pub fn adjust_brightness(data: &mut [u8], width: u32, height: u32, stride: u32, delta: i16) {
    let simd_width = (width as usize) & !3;
    let pixel_stride = (width as usize) * 4;
    for row in 0..height as usize {
        let row_start = row * (stride as usize);
        let row_data = &mut data[row_start..row_start + pixel_stride];
        let mut i = 0;
        while i < simd_width * 4 {
            unsafe {
                let ptr = row_data.as_mut_ptr().add(i);
                let v = _mm_loadu_si128(ptr as *const __m128i);
                let delta_v = _mm_set1_epi16(delta);
                let result = _mm_adds_epi16(v, delta_v);
                _mm_storeu_si128(ptr as *mut __m128i, result);
            }
            i += 16;
        }
        while i < pixel_stride {
            let val = row_data[i] as i16 + delta;
            row_data[i] = val.clamp(0, 255) as u8;
            i += 1;
        }
    }
}
/// Adjusts contrast by scaling around mid-gray.
pub fn adjust_contrast(data: &mut [u8], width: u32, height: u32, stride: u32, factor: f32) {
    let simd_width = (width as usize) & !3;
    let pixel_stride = (width as usize) * 4;
    let scale = factor;
    let offset = 128.0 * (1.0 - factor);
    for row in 0..height as usize {
        let row_start = row * (stride as usize);
        let row_data = &mut data[row_start..row_start + pixel_stride];
        let mut i = 0;
        while i < simd_width * 4 {
            unsafe {
                let ptr = row_data.as_mut_ptr().add(i);
                let v = _mm_loadu_si128(ptr as *const __m128i);
                let v_f32 = _mm_cvtepi32_ps(v);
                let scale_v = _mm_set1_ps(scale);
                let offset_v = _mm_set1_ps(offset);
                let result = _mm_add_ps(_mm_mul_ps(v_f32, scale_v), offset_v);
                let result_i32 = _mm_cvtps_epi32(result);
                _mm_storeu_si128(ptr as *mut __m128i, result_i32);
            }
            i += 16;
        }
        while i < pixel_stride {
            let val = row_data[i] as f32 * scale + offset;
            row_data[i] = val.clamp(0.0, 255.0) as u8;
            i += 1;
        }
    }
}
/// Inverts all colors (255 - value).
pub fn invert(data: &mut [u8], width: u32, height: u32, stride: u32) {
    let simd_width = (width as usize) & !3;
    let pixel_stride = (width as usize) * 4;
    for row in 0..height as usize {
        let row_start = row * (stride as usize);
        let row_data = &mut data[row_start..row_start + pixel_stride];
        let mut i = 0;
        while i < simd_width * 4 {
            unsafe {
                let ptr = row_data.as_mut_ptr().add(i);
                let v = _mm_loadu_si128(ptr as *const __m128i);
                let max_v = _mm_set1_epi8(-1);
                let result = _mm_xor_si128(v, max_v);
                _mm_storeu_si128(ptr as *mut __m128i, result);
            }
            i += 16;
        }
        while i < pixel_stride {
            row_data[i] = 255 - row_data[i];
            i += 1;
        }
    }
}
/// Converts to grayscale using luminance weights (0.299R + 0.587G + 0.114B).
pub fn to_grayscale(src: &[u8], dst: &mut [u8], width: u32, height: u32, src_stride: u32, dst_stride: u32) {
    let simd_width = (width as usize) & !3;
    let pixel_stride = (width as usize) * 4;
    for row in 0..height as usize {
        let src_start = row * (src_stride as usize);
        let dst_start = row * (dst_stride as usize);
        let src_row = &src[src_start..src_start + pixel_stride];
        let dst_row = &mut dst[dst_start..dst_start + pixel_stride];
        let mut i = 0;
        while i < simd_width * 4 {
            unsafe {
                let src_ptr = src_row.as_ptr().add(i) as *const __m128i;
                let dst_ptr = dst_row.as_mut_ptr().add(i) as *mut __m128i;
                let v = _mm_loadu_si128(src_ptr);
                let r = _mm_and_si128(v, _mm_set1_epi32(0xFF));
                let g = _mm_and_si128(_mm_srli_epi32(v, 8), _mm_set1_epi32(0xFF));
                let b = _mm_and_si128(_mm_srli_epi32(v, 16), _mm_set1_epi32(0xFF));
                let lum = _mm_add_epi32(_mm_add_epi32(_mm_mullo_epi32(r, _mm_set1_epi32(77)), _mm_mullo_epi32(g, _mm_set1_epi32(150))), _mm_mullo_epi32(b, _mm_set1_epi32(29)));
                let lum = _mm_srli_epi32(lum, 8);
                let lum_v = _mm_or_si128(_mm_or_si128(lum, _mm_slli_epi32(lum, 8)), _mm_or_si128(_mm_slli_epi32(lum, 16), _mm_set1_epi32(-16777216)));
                _mm_storeu_si128(dst_ptr, lum_v);
            }
            i += 16;
        }
        while i < pixel_stride {
            let r = src_row[i] as u32;
            let g = src_row[i + 1] as u32;
            let b = src_row[i + 2] as u32;
            let lum = ((r * 77 + g * 150 + b * 29) >> 8) as u8;
            dst_row[i] = lum;
            dst_row[i + 1] = lum;
            dst_row[i + 2] = lum;
            dst_row[i + 3] = src_row[i + 3];
            i += 4;
        }
    }
}
/// Alpha blends src over dst.
pub fn alpha_blend(dst: &mut [u8], src: &[u8], width: u32, height: u32, dst_stride: u32, src_stride: u32) {
    let simd_width = (width as usize) & !3;
    let pixel_stride = (width as usize) * 4;
    for row in 0..height as usize {
        let src_start = row * (src_stride as usize);
        let dst_start = row * (dst_stride as usize);
        let src_row = &src[src_start..src_start + pixel_stride];
        let dst_row = &mut dst[dst_start..dst_start + pixel_stride];
        let mut i = 0;
        while i < simd_width * 4 {
            unsafe {
                let src_ptr = src_row.as_ptr().add(i) as *const __m128i;
                let dst_ptr = dst_row.as_mut_ptr().add(i) as *mut __m128i;
                let src_v = _mm_loadu_si128(src_ptr);
                let dst_v = _mm_loadu_si128(dst_ptr);
                let src_a = _mm_and_si128(_mm_srli_epi32(src_v, 24), _mm_set1_epi32(0xFF));
                let inv_a = _mm_sub_epi32(_mm_set1_epi32(255), src_a);
                let src_lo = _mm_unpacklo_epi8(src_v, _mm_setzero_si128());
                let src_hi = _mm_unpackhi_epi8(src_v, _mm_setzero_si128());
                let dst_lo = _mm_unpacklo_epi8(dst_v, _mm_setzero_si128());
                let dst_hi = _mm_unpackhi_epi8(dst_v, _mm_setzero_si128());
                let a_lo = _mm_unpacklo_epi32(src_a, src_a);
                let a_hi = _mm_unpackhi_epi32(src_a, src_a);
                let inv_lo = _mm_unpacklo_epi32(inv_a, inv_a);
                let inv_hi = _mm_unpackhi_epi32(inv_a, inv_a);
                let blend_lo = _mm_add_epi16(_mm_mullo_epi16(src_lo, a_lo), _mm_mullo_epi16(dst_lo, inv_lo));
                let blend_hi = _mm_add_epi16(_mm_mullo_epi16(src_hi, a_hi), _mm_mullo_epi16(dst_hi, inv_hi));
                let result = _mm_packus_epi16(_mm_srli_epi16(blend_lo, 8), _mm_srli_epi16(blend_hi, 8));
                _mm_storeu_si128(dst_ptr, result);
            }
            i += 16;
        }
        while i < pixel_stride {
            let src_a = src_row[i + 3] as u16;
            let inv_a = 255 - src_a;
            for c in 0..3 {
                dst_row[i + c] = ((src_row[i + c] as u16 * src_a + dst_row[i + c] as u16 * inv_a) >> 8) as u8;
            }
            i += 4;
        }
    }
}
