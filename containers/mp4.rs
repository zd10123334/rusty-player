// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! MP4 / QuickTime container reader backed by Symphonia ISOMP4 demuxer (with full video playback
//! handled seamlessly by the Rusty Player engine).

use crate::container;
use crate::containers::symphonia_container::SymphoniaContainerReader;

pub const CONTAINER_READER: container::RegisteredContainerReader =
    container::RegisteredContainerReader {
        mime_types: &[
            "audio/mp4",
            "audio/quicktime",
            "video/mp4",
            "video/quicktime",
        ],
        read: SymphoniaContainerReader::open,
    };
