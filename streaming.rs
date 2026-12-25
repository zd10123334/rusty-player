// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};

pub trait StreamReader: Read + Seek + Send + Sync {
    /// Returns the number of bytes available in this stream.
    fn available_size(&self) -> u64;
    /// Returns the total number of octets in this stream, including those that are not yet
    /// available.
    fn total_size(&self) -> u64;
}

impl StreamReader for File {
    fn available_size(&self) -> u64 {
        self.total_size()
    }
    fn total_size(&self) -> u64 {
        self.metadata().map(|m| m.len()).unwrap_or(0)
    }
}

impl StreamReader for BufReader<File> {
    fn available_size(&self) -> u64 {
        self.total_size()
    }
    fn total_size(&self) -> u64 {
        self.get_ref().metadata().map(|m| m.len()).unwrap_or(0)
    }
}

impl StreamReader for Cursor<Vec<u8>> {
    fn available_size(&self) -> u64 {
        self.get_ref().len() as u64
    }
    fn total_size(&self) -> u64 {
        self.get_ref().len() as u64
    }
}
