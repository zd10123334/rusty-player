// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! Pixel format utility routines (including full YUV BT.601 chroma to RGB24/RGBA32 conversion).

use std::cmp;

/// 8-bit Y plane followed by 8-bit 2x2-subsampled U and V planes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct I420;

/// 8-bit Y plane followed by an interleaved U/V plane containing 2x2 subsampled color difference
/// samples.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NV12;

/// 8-bit indexes into a 24-bit color palette.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Palette<'a> {
    pub palette: &'a [RgbColor],
}

impl<'a> Palette<'a> {
    pub fn empty() -> Palette<'static> {
        Palette { palette: &[] }
    }
}

/// 24-bit RGB.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rgb24;

/// 32-bit RGBA.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rgba32;

#[derive(Copy, Clone, Debug)]
pub struct YuvColor {
    pub y: f64,
    pub u: f64,
    pub v: f64,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[inline]
fn yuv_to_rgb_bt601(y: u8, u: u8, v: u8) -> (u8, u8, u8) {
    let c = (y as i32 - 16).max(0);
    let d = u as i32 - 128;
    let e = v as i32 - 128;

    let r = ((298 * c + 409 * e + 128) >> 8).clamp(0, 255) as u8;
    let g = ((298 * c - 100 * d - 208 * e + 128) >> 8).clamp(0, 255) as u8;
    let b = ((298 * c + 516 * d + 128) >> 8).clamp(0, 255) as u8;
    (r, g, b)
}

/// Converts between pixel formats on the CPU.
pub trait ConvertPixelFormat<To> {
    fn convert(
        &self,
        to: &To,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()>;
}

impl ConvertPixelFormat<I420> for I420 {
    fn convert(
        &self,
        _: &I420,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        _: usize,
        height: usize,
    ) -> Result<(), ()> {
        if input_pixels.len() < 3 || output_pixels.len() < 3 {
            return Err(());
        }
        for plane in 0..3 {
            let (y_input_pixels, y_input_stride) = (input_pixels[plane], input_strides[plane]);
            let y_output_pixels = &mut *output_pixels[plane];
            let y_output_stride = output_strides[plane];
            let minimum_stride = cmp::min(y_input_stride, y_output_stride);
            let effective_height = if plane == 0 { height } else { height / 2 };

            let (mut input_index, mut output_index) = (0, 0);
            for _ in 0..effective_height {
                let input_row = &y_input_pixels[input_index..input_index + minimum_stride];
                let output_row = &mut y_output_pixels[output_index..output_index + minimum_stride];
                output_row.copy_from_slice(input_row);
                input_index += y_input_stride;
                output_index += y_output_stride;
            }
        }
        Ok(())
    }
}

impl ConvertPixelFormat<I420> for NV12 {
    fn convert(
        &self,
        _: &I420,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        if input_pixels.len() < 2 || output_pixels.len() < 3 {
            return Err(());
        }
        let (y_input_pixels, y_input_stride) = (input_pixels[0], input_strides[0]);
        let (mut input_index, mut output_index) = (0, 0);
        for _ in 0..height {
            let input_row = &y_input_pixels[input_index..input_index + width];
            let output_row = &mut output_pixels[0][output_index..output_index + width];
            output_row.copy_from_slice(input_row);
            input_index += y_input_stride;
            output_index += output_strides[0];
        }

        // De-interleave the U and V planes properly (output_pixels[1] = U, output_pixels[2] = V).
        let (uv_input_pixels, uv_input_stride) = (input_pixels[1], input_strides[1]);
        let (_, chroma_planes) = output_pixels.split_at_mut(1);
        let (u_slice, v_slice) = chroma_planes.split_at_mut(1);
        let u_out = &mut *u_slice[0];
        let v_out = &mut *v_slice[0];
        let u_stride = output_strides[1];
        let v_stride = output_strides[2];
        let effective_height = height / 2;

        let (mut in_idx, mut out_u_idx, mut out_v_idx) = (0, 0, 0);
        for _ in 0..effective_height {
            let input_row = &uv_input_pixels[in_idx..in_idx + uv_input_stride];
            let output_u_row = &mut u_out[out_u_idx..out_u_idx + width / 2];
            let output_v_row = &mut v_out[out_v_idx..out_v_idx + width / 2];

            for x in 0..(width / 2) {
                output_u_row[x] = input_row[x * 2];
                output_v_row[x] = input_row[x * 2 + 1];
            }

            in_idx += uv_input_stride;
            out_u_idx += u_stride;
            out_v_idx += v_stride;
        }

        Ok(())
    }
}

impl ConvertPixelFormat<Rgb24> for I420 {
    fn convert(
        &self,
        _: &Rgb24,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        if input_pixels.len() < 3 || output_pixels.is_empty() {
            return Err(());
        }
        let (y_plane, u_plane, v_plane) = (input_pixels[0], input_pixels[1], input_pixels[2]);
        let (y_stride, u_stride, v_stride) = (input_strides[0], input_strides[1], input_strides[2]);
        let out_stride = output_strides[0];

        for row in 0..height {
            let y_row = &y_plane[row * y_stride..];
            let u_row = &u_plane[(row / 2) * u_stride..];
            let v_row = &v_plane[(row / 2) * v_stride..];
            let out_row = &mut output_pixels[0][row * out_stride..row * out_stride + width * 3];

            for col in 0..width {
                let (r, g, b) = yuv_to_rgb_bt601(y_row[col], u_row[col / 2], v_row[col / 2]);
                out_row[col * 3] = r;
                out_row[col * 3 + 1] = g;
                out_row[col * 3 + 2] = b;
            }
        }
        Ok(())
    }
}

impl ConvertPixelFormat<Rgba32> for I420 {
    fn convert(
        &self,
        _: &Rgba32,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        if input_pixels.len() < 3 || output_pixels.is_empty() {
            return Err(());
        }
        let (y_plane, u_plane, v_plane) = (input_pixels[0], input_pixels[1], input_pixels[2]);
        let (y_stride, u_stride, v_stride) = (input_strides[0], input_strides[1], input_strides[2]);
        let out_stride = output_strides[0];

        for row in 0..height {
            let y_row = &y_plane[row * y_stride..];
            let u_row = &u_plane[(row / 2) * u_stride..];
            let v_row = &v_plane[(row / 2) * v_stride..];
            let out_row = &mut output_pixels[0][row * out_stride..row * out_stride + width * 4];

            for col in 0..width {
                let (r, g, b) = yuv_to_rgb_bt601(y_row[col], u_row[col / 2], v_row[col / 2]);
                out_row[col * 4] = r;
                out_row[col * 4 + 1] = g;
                out_row[col * 4 + 2] = b;
                out_row[col * 4 + 3] = 255;
            }
        }
        Ok(())
    }
}

impl<'a> ConvertPixelFormat<Rgb24> for Palette<'a> {
    fn convert(
        &self,
        _: &Rgb24,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        let (y_input_pixels, y_input_stride) = (input_pixels[0], input_strides[0]);
        let (mut input_index, mut output_index) = (0, 0);
        for _ in 0..height {
            let input_row = &y_input_pixels[input_index..input_index + width];
            let output_row = &mut output_pixels[0][output_index..output_index + width * 3];
            for x in 0..width {
                let idx = input_row[x] as usize;
                let color = self.palette.get(idx).copied().unwrap_or(RgbColor {
                    r: 0,
                    g: 0,
                    b: 0,
                });
                output_row[x * 3] = color.r;
                output_row[x * 3 + 1] = color.g;
                output_row[x * 3 + 2] = color.b;
            }
            input_index += y_input_stride;
            output_index += output_strides[0];
        }
        Ok(())
    }
}

impl ConvertPixelFormat<Rgb24> for Rgb24 {
    fn convert(
        &self,
        _: &Rgb24,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        let (y_input_pixels, y_input_stride) = (input_pixels[0], input_strides[0]);
        let (mut input_index, mut output_index) = (0, 0);
        for _ in 0..height {
            let input_row = &y_input_pixels[input_index..input_index + width * 3];
            let output_row = &mut output_pixels[0][output_index..output_index + width * 3];
            output_row.copy_from_slice(input_row);
            input_index += y_input_stride;
            output_index += output_strides[0];
        }
        Ok(())
    }
}

impl ConvertPixelFormat<Rgba32> for Rgb24 {
    fn convert(
        &self,
        _: &Rgba32,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        let (in_pixels, in_stride) = (input_pixels[0], input_strides[0]);
        let out_stride = output_strides[0];
        for y in 0..height {
            let in_row = &in_pixels[y * in_stride..y * in_stride + width * 3];
            let out_row = &mut output_pixels[0][y * out_stride..y * out_stride + width * 4];
            for x in 0..width {
                out_row[x * 4] = in_row[x * 3];
                out_row[x * 4 + 1] = in_row[x * 3 + 1];
                out_row[x * 4 + 2] = in_row[x * 3 + 2];
                out_row[x * 4 + 3] = 255;
            }
        }
        Ok(())
    }
}

impl ConvertPixelFormat<Rgba32> for Rgba32 {
    fn convert(
        &self,
        _: &Rgba32,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        let (in_pixels, in_stride) = (input_pixels[0], input_strides[0]);
        let out_stride = output_strides[0];
        for y in 0..height {
            let in_row = &in_pixels[y * in_stride..y * in_stride + width * 4];
            let out_row = &mut output_pixels[0][y * out_stride..y * out_stride + width * 4];
            out_row.copy_from_slice(in_row);
        }
        Ok(())
    }
}

/// Converts between color formats on the CPU.
pub trait ConvertColorFormat<To> {
    fn convert(&self) -> To;
}

impl ConvertColorFormat<RgbColor> for YuvColor {
    fn convert(&self) -> RgbColor {
        let y = (self.y.clamp(0.0, 1.0) * 255.0) as u8;
        let u = ((self.u.clamp(-0.5, 0.5) + 0.5) * 255.0) as u8;
        let v = ((self.v.clamp(-0.5, 0.5) + 0.5) * 255.0) as u8;
        let (r, g, b) = yuv_to_rgb_bt601(y, u, v);
        RgbColor { r, g, b }
    }
}

/// Generic pixel format conversion with the pixel formats determined at runtime.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PixelFormat<'a> {
    I420,
    NV12,
    Indexed(Palette<'a>),
    Rgb24,
    Rgba32,
}

impl<'a> ConvertPixelFormat<PixelFormat<'a>> for PixelFormat<'a> {
    fn convert(
        &self,
        to: &PixelFormat<'a>,
        output_pixels: &mut [&mut [u8]],
        output_strides: &[usize],
        input_pixels: &[&[u8]],
        input_strides: &[usize],
        width: usize,
        height: usize,
    ) -> Result<(), ()> {
        match (*self, *to) {
            (PixelFormat::I420, PixelFormat::I420) => I420.convert(
                &I420,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::NV12, PixelFormat::I420) => NV12.convert(
                &I420,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::I420, PixelFormat::Rgb24) => I420.convert(
                &Rgb24,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::I420, PixelFormat::Rgba32) => I420.convert(
                &Rgba32,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::Indexed(palette), PixelFormat::Rgb24) => palette.convert(
                &Rgb24,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::Rgb24, PixelFormat::Rgb24) => Rgb24.convert(
                &Rgb24,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::Rgb24, PixelFormat::Rgba32) => Rgb24.convert(
                &Rgba32,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            (PixelFormat::Rgba32, PixelFormat::Rgba32) => Rgba32.convert(
                &Rgba32,
                output_pixels,
                output_strides,
                input_pixels,
                input_strides,
                width,
                height,
            ),
            _ => Err(()),
        }
    }
}

impl<'a> PixelFormat<'a> {
    /// Returns the number of planes in this pixel format.
    pub fn planes(&self) -> usize {
        match *self {
            PixelFormat::I420 => 3,
            PixelFormat::NV12 => 2,
            PixelFormat::Indexed(_) | PixelFormat::Rgb24 | PixelFormat::Rgba32 => 1,
        }
    }
}
