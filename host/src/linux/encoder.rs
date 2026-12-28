/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

use crate::error::Error;
use bytes::Bytes;
use openh264::OpenH264API;
use openh264::encoder::{BitRate, EncoderConfig, FrameRate, UsageType, VuiConfig};
use openh264::formats::YUVSlices;
use yuv::{
    YuvChromaSubsampling, YuvConversionMode, YuvPlanarImageMut, YuvRange, YuvStandardMatrix,
    bgra_to_yuv420, rgba_to_yuv420,
};

#[derive(Copy, Clone)]
pub enum PixelFormat {
    Bgra,
    Rgba,
}

impl TryFrom<u32> for PixelFormat {
    type Error = Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match &value.to_le_bytes() {
            b"XR24" | b"AR24" => Ok(Self::Bgra),
            b"XB24" | b"AB24" => Ok(Self::Rgba),
            _ => Err(Error::UnsupportedDisplayMode),
        }
    }
}

impl From<PixelFormat> for u32 {
    fn from(value: PixelFormat) -> Self {
        match value {
            PixelFormat::Bgra => u32::from_le_bytes(*b"XR24"),
            PixelFormat::Rgba => u32::from_le_bytes(*b"XB24"),
        }
    }
}

pub struct H264Encoder {
    encoder: openh264::encoder::Encoder,
    image: YuvPlanarImageMut<'static, u8>,
    width: u32,
    height: u32,
    stride: u32,
}

impl H264Encoder {
    pub fn new(width: u32, height: u32, frame_rate: u32, stride: u32) -> Result<Self, Error> {
        if width == 0 || height == 0 || !width.is_multiple_of(2) || !height.is_multiple_of(2) {
            return Err(Error::UnsupportedDisplayMode);
        }

        let h264_config = EncoderConfig::new()
            .usage_type(UsageType::ScreenContentRealTime)
            .adaptive_quantization(false)
            .background_detection(false)
            .max_frame_rate(FrameRate::from_hz(frame_rate as f32))
            .bitrate(BitRate::from_bps(8_000_000)) // TODO: adaptive bitrate
            .vui(VuiConfig::bt709());
        let encoder =
            openh264::encoder::Encoder::with_api_config(OpenH264API::from_source(), h264_config)?;
        let image = YuvPlanarImageMut::alloc(width, height, YuvChromaSubsampling::Yuv420);

        Ok(Self {
            encoder,
            image,
            width,
            height,
            stride,
        })
    }

    pub fn raw_to_h264(
        &mut self,
        buffer: &[u8],
        pixel_format: PixelFormat,
    ) -> Result<Bytes, Error> {
        match pixel_format {
            PixelFormat::Bgra => bgra_to_yuv420(
                &mut self.image,
                buffer,
                self.stride,
                YuvRange::Limited,
                YuvStandardMatrix::Bt709,
                YuvConversionMode::Balanced,
            )?,
            PixelFormat::Rgba => rgba_to_yuv420(
                &mut self.image,
                buffer,
                self.stride,
                YuvRange::Limited,
                YuvStandardMatrix::Bt709,
                YuvConversionMode::Balanced,
            )?,
        }

        let slices = YUVSlices::new(
            (
                self.image.y_plane.borrow(),
                self.image.u_plane.borrow(),
                self.image.v_plane.borrow(),
            ),
            (self.width as usize, self.height as usize),
            (
                self.image.y_stride as usize,
                self.image.u_stride as usize,
                self.image.v_stride as usize,
            ),
        );

        let stream = self.encoder.encode(&slices)?;
        Ok(Bytes::from(stream.to_vec()))
    }
}
