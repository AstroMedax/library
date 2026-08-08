//! Deteksi tipe file via magic bytes (port dari Fomo `file_type.rs`).
//!
//! Mendeteksi 130+ format: image, video, audio, dokumen, arsip, executable,
//! script, database, font, sertifikat, virtual disk, dan lainnya. Zero-dependency
//! (hanya `std`), tersedia tanpa feature gate.
//!
//! # Contoh
//! ```ignore
//! use velox::prelude::*;
//!
//! let dt = detect(b"\x89PNG\r\n\x1a\n...");
//! assert_eq!(dt.ext, "png");
//! assert!(dt.is_image());
//! ```

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use crate::binary::is_text;
use crate::error::{VeloxError, VeloxResult};

// =======================================================================
// DETECTED TYPE
// =======================================================================

/// Hasil deteksi tipe file.
#[derive(Debug, Clone)]
pub struct DetectedType {
    /// MIME type, mis. `"image/png"`.
    pub mime: &'static str,
    /// Ekstensi, mis. `"png"` (kosong untuk tipe tak dikenal / file kosong).
    pub ext: &'static str,
    /// Deskripsi singkat, mis. `"PNG Image"`.
    pub description: &'static str,
}

impl DetectedType {
    pub fn is_image(&self) -> bool {
        matches!(
            self.ext,
            "jpg"
                | "jpeg"
                | "png"
                | "gif"
                | "webp"
                | "bmp"
                | "tiff"
                | "tif"
                | "svg"
                | "ico"
                | "cur"
                | "psd"
                | "cr2"
                | "nef"
                | "jp2"
                | "iff"
        )
    }

    pub fn is_video(&self) -> bool {
        matches!(
            self.ext,
            "mp4" | "m4v" | "mov" | "webm" | "mkv" | "avi" | "mpeg" | "mpg" | "flv" | "wmv" | "3gp"
        )
    }

    pub fn is_audio(&self) -> bool {
        matches!(
            self.ext,
            "mp3"
                | "wav"
                | "flac"
                | "ogg"
                | "m4a"
                | "wma"
                | "midi"
                | "mid"
                | "aiff"
                | "amr"
                | "ape"
        )
    }

    pub fn is_document(&self) -> bool {
        matches!(
            self.ext,
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "rtf" | "epub"
        )
    }

    pub fn is_archive(&self) -> bool {
        matches!(
            self.ext,
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "z" | "cab" | "zoo"
        )
    }

    pub fn is_font(&self) -> bool {
        matches!(self.ext, "ttf" | "otf" | "woff" | "woff2")
    }

    pub fn is_database(&self) -> bool {
        matches!(self.ext, "sqlite" | "dbf" | "mdb")
    }

    pub fn is_certificate(&self) -> bool {
        matches!(self.ext, "pem" | "der")
    }

    pub fn is_dangerous(&self) -> bool {
        matches!(
            self.ext,
            "exe"
                | "dll"
                | "elf"
                | "mach"
                | "sh"
                | "py"
                | "rb"
                | "pl"
                | "php"
                | "js"
                | "jar"
                | "dex"
                | "apk"
        )
    }
}

// =======================================================================
// ERROR
// =======================================================================

/// Detail ketidakcocokan ekstensi file dengan tipe hasil deteksi.
#[derive(Debug, Clone)]
pub struct FileValidationError {
    pub field: String,
    pub filename: String,
    pub message: String,
    pub real_type: String,
    pub real_mime: String,
    pub allowed_types: Vec<String>,
    pub allowed_mimes: Vec<String>,
}

impl std::fmt::Display for FileValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut msg = format!("{} (filename: {}", self.message, self.filename);
        if !self.real_type.is_empty() {
            msg.push_str(&format!(", real type: {}", self.real_type));
        }
        if !self.real_mime.is_empty() {
            msg.push_str(&format!(", MIME: {}", self.real_mime));
        }
        if !self.allowed_types.is_empty() {
            msg.push_str(&format!(
                ", allowed types: {}",
                self.allowed_types.join(", ")
            ));
        }
        if !self.allowed_mimes.is_empty() {
            msg.push_str(&format!(
                ", allowed MIME: {}",
                self.allowed_mimes.join(", ")
            ));
        }
        msg.push(')');
        write!(f, "{msg}")
    }
}

impl std::error::Error for FileValidationError {}

// =======================================================================
// FILE SIGNATURE
// =======================================================================

#[derive(Debug, Clone)]
struct FileSignature {
    bytes: &'static [u8],
    offset: usize,
    mime: &'static str,
    ext: &'static str,
    description: &'static str,
}

const SIG_JPEG: FileSignature = FileSignature {
    bytes: &[0xFF, 0xD8, 0xFF],
    offset: 0,
    mime: "image/jpeg",
    ext: "jpg",
    description: "JPEG Image",
};

static FILE_SIGNATURES: &[FileSignature] = &[
    SIG_JPEG,
    FileSignature {
        bytes: &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A],
        offset: 0,
        mime: "image/png",
        ext: "png",
        description: "PNG Image",
    },
    FileSignature {
        bytes: b"GIF87a",
        offset: 0,
        mime: "image/gif",
        ext: "gif",
        description: "GIF Image (87a)",
    },
    FileSignature {
        bytes: b"GIF89a",
        offset: 0,
        mime: "image/gif",
        ext: "gif",
        description: "GIF Image (89a)",
    },
    FileSignature {
        bytes: b"RIFF",
        offset: 0,
        mime: "image/webp",
        ext: "webp",
        description: "WebP Image",
    },
    FileSignature {
        bytes: &[0x42, 0x4D],
        offset: 0,
        mime: "image/bmp",
        ext: "bmp",
        description: "BMP Image",
    },
    FileSignature {
        bytes: &[0x49, 0x49, 0x2A, 0x00],
        offset: 0,
        mime: "image/tiff",
        ext: "tiff",
        description: "TIFF Image (Little-endian)",
    },
    FileSignature {
        bytes: &[0x4D, 0x4D, 0x00, 0x2A],
        offset: 0,
        mime: "image/tiff",
        ext: "tiff",
        description: "TIFF Image (Big-endian)",
    },
    FileSignature {
        bytes: b"<?xml",
        offset: 0,
        mime: "image/svg+xml",
        ext: "svg",
        description: "SVG Image",
    },
    FileSignature {
        bytes: b"<svg",
        offset: 0,
        mime: "image/svg+xml",
        ext: "svg",
        description: "SVG Image",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x01, 0x00],
        offset: 0,
        mime: "image/x-icon",
        ext: "ico",
        description: "ICO Icon",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x02, 0x00],
        offset: 0,
        mime: "image/x-icon",
        ext: "cur",
        description: "CUR Cursor",
    },
    FileSignature {
        bytes: b"II\x2A\x00\x10\x00\x00\x00CR",
        offset: 0,
        mime: "image/x-canon-cr2",
        ext: "cr2",
        description: "Canon RAW Image",
    },
    FileSignature {
        bytes: &[0x49, 0x49, 0x2A, 0x00],
        offset: 0,
        mime: "image/x-nikon-nef",
        ext: "nef",
        description: "Nikon RAW Image",
    },
    FileSignature {
        bytes: b"8BPS",
        offset: 0,
        mime: "image/vnd.adobe.photoshop",
        ext: "psd",
        description: "Adobe Photoshop",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x00, 0x0C, 0x6A, 0x50, 0x20, 0x20],
        offset: 0,
        mime: "image/jp2",
        ext: "jp2",
        description: "JPEG 2000",
    },
    FileSignature {
        bytes: b"FORM",
        offset: 0,
        mime: "image/x-ilbm",
        ext: "iff",
        description: "IFF Image",
    },
    // Videos
    FileSignature {
        bytes: b"ftyp",
        offset: 4,
        mime: "video/mp4",
        ext: "mp4",
        description: "MP4 Video",
    },
    FileSignature {
        bytes: b"ftypmp4",
        offset: 4,
        mime: "video/mp4",
        ext: "mp4",
        description: "MP4 Video",
    },
    FileSignature {
        bytes: b"ftypisom",
        offset: 4,
        mime: "video/mp4",
        ext: "mp4",
        description: "MP4 Video (isom)",
    },
    FileSignature {
        bytes: b"ftypMSNV",
        offset: 4,
        mime: "video/mp4",
        ext: "mp4",
        description: "MP4 Video (MSNV)",
    },
    FileSignature {
        bytes: b"ftypavc1",
        offset: 4,
        mime: "video/mp4",
        ext: "mp4",
        description: "MP4 Video (AVC)",
    },
    FileSignature {
        bytes: b"ftypM4V",
        offset: 4,
        mime: "video/x-m4v",
        ext: "m4v",
        description: "M4V Video",
    },
    FileSignature {
        bytes: b"ftypqt",
        offset: 4,
        mime: "video/quicktime",
        ext: "mov",
        description: "QuickTime Video",
    },
    FileSignature {
        bytes: &[0x1A, 0x45, 0xDF, 0xA3],
        offset: 0,
        mime: "video/x-matroska",
        ext: "mkv",
        description: "Matroska / WebM Video",
    },
    FileSignature {
        bytes: b"RIFF",
        offset: 0,
        mime: "video/avi",
        ext: "avi",
        description: "AVI Video",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x01, 0xBA],
        offset: 0,
        mime: "video/mpeg",
        ext: "mpeg",
        description: "MPEG Video",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x01, 0xB3],
        offset: 0,
        mime: "video/mpeg",
        ext: "mpg",
        description: "MPEG Video",
    },
    FileSignature {
        bytes: b"FLV",
        offset: 0,
        mime: "video/x-flv",
        ext: "flv",
        description: "Flash Video",
    },
    FileSignature {
        bytes: &[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11],
        offset: 0,
        mime: "video/x-ms-wmv",
        ext: "wmv",
        description: "Windows Media Video",
    },
    FileSignature {
        bytes: &[0x00, 0x00, 0x00, 0x14, 0x66, 0x74, 0x79, 0x70],
        offset: 0,
        mime: "video/3gpp",
        ext: "3gp",
        description: "3GPP Video",
    },
    // Audio
    FileSignature {
        bytes: b"ID3",
        offset: 0,
        mime: "audio/mpeg",
        ext: "mp3",
        description: "MP3 Audio",
    },
    FileSignature {
        bytes: &[0xFF, 0xFB],
        offset: 0,
        mime: "audio/mpeg",
        ext: "mp3",
        description: "MP3 Audio",
    },
    FileSignature {
        bytes: &[0xFF, 0xF3],
        offset: 0,
        mime: "audio/mpeg",
        ext: "mp3",
        description: "MP3 Audio",
    },
    FileSignature {
        bytes: &[0xFF, 0xF2],
        offset: 0,
        mime: "audio/mpeg",
        ext: "mp3",
        description: "MP3 Audio",
    },
    FileSignature {
        bytes: b"RIFF",
        offset: 0,
        mime: "audio/wav",
        ext: "wav",
        description: "WAV Audio",
    },
    FileSignature {
        bytes: b"fLaC",
        offset: 0,
        mime: "audio/flac",
        ext: "flac",
        description: "FLAC Audio",
    },
    FileSignature {
        bytes: b"OggS",
        offset: 0,
        mime: "audio/ogg",
        ext: "ogg",
        description: "OGG Audio",
    },
    FileSignature {
        bytes: b"ftypM4A",
        offset: 4,
        mime: "audio/m4a",
        ext: "m4a",
        description: "M4A Audio",
    },
    FileSignature {
        bytes: &[0x4D, 0x54, 0x68, 0x64],
        offset: 0,
        mime: "audio/midi",
        ext: "midi",
        description: "MIDI Audio",
    },
    FileSignature {
        bytes: &[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11],
        offset: 0,
        mime: "audio/x-ms-wma",
        ext: "wma",
        description: "Windows Media Audio",
    },
    FileSignature {
        bytes: b"FORM",
        offset: 0,
        mime: "audio/aiff",
        ext: "aiff",
        description: "AIFF Audio",
    },
    FileSignature {
        bytes: &[0x23, 0x21, 0x41, 0x4D, 0x52],
        offset: 0,
        mime: "audio/amr",
        ext: "amr",
        description: "AMR Audio",
    },
    FileSignature {
        bytes: b"MAC ",
        offset: 0,
        mime: "audio/x-ape",
        ext: "ape",
        description: "APE Audio",
    },
    // Documents
    FileSignature {
        bytes: b"%PDF-",
        offset: 0,
        mime: "application/pdf",
        ext: "pdf",
        description: "PDF Document",
    },
    FileSignature {
        bytes: &[0x50, 0x4B, 0x03, 0x04],
        offset: 0,
        mime: "application/zip",
        ext: "zip",
        description: "ZIP Archive / Office Document",
    },
    FileSignature {
        bytes: &[0x50, 0x4B, 0x05, 0x06],
        offset: 0,
        mime: "application/zip",
        ext: "zip",
        description: "ZIP Archive (empty)",
    },
    FileSignature {
        bytes: &[0x50, 0x4B, 0x07, 0x08],
        offset: 0,
        mime: "application/zip",
        ext: "zip",
        description: "ZIP Archive (spanned)",
    },
    FileSignature {
        bytes: &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1],
        offset: 0,
        mime: "application/msword",
        ext: "doc",
        description: "Microsoft Word (Old)",
    },
    FileSignature {
        bytes: &[0x09, 0x04, 0x06, 0x00, 0x00, 0x00, 0x10, 0x00],
        offset: 0,
        mime: "application/vnd.ms-excel",
        ext: "xls",
        description: "Microsoft Excel (Old)",
    },
    FileSignature {
        bytes: b"{\\rtf",
        offset: 0,
        mime: "application/rtf",
        ext: "rtf",
        description: "Rich Text Format",
    },
    FileSignature {
        bytes: &[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00],
        offset: 0,
        mime: "application/x-xz",
        ext: "xz",
        description: "XZ Archive",
    },
    FileSignature {
        bytes: b"PK\x03\x04",
        offset: 0,
        mime: "application/epub+zip",
        ext: "epub",
        description: "EPUB eBook",
    },
    // Archives
    FileSignature {
        bytes: &[0x1F, 0x8B, 0x08],
        offset: 0,
        mime: "application/gzip",
        ext: "gz",
        description: "GZIP Archive",
    },
    FileSignature {
        bytes: b"Rar!\x1A\x07\x00",
        offset: 0,
        mime: "application/x-rar-compressed",
        ext: "rar",
        description: "RAR Archive (v1.5+)",
    },
    FileSignature {
        bytes: b"Rar!\x1A\x07\x01\x00",
        offset: 0,
        mime: "application/x-rar-compressed",
        ext: "rar",
        description: "RAR Archive (v5.0+)",
    },
    FileSignature {
        bytes: b"7z\xBC\xAF\x27\x1C",
        offset: 0,
        mime: "application/x-7z-compressed",
        ext: "7z",
        description: "7-Zip Archive",
    },
    FileSignature {
        bytes: b"ustar",
        offset: 257,
        mime: "application/x-tar",
        ext: "tar",
        description: "TAR Archive",
    },
    FileSignature {
        bytes: &[0x42, 0x5A, 0x68],
        offset: 0,
        mime: "application/x-bzip2",
        ext: "bz2",
        description: "BZIP2 Archive",
    },
    FileSignature {
        bytes: &[0x5A, 0x4F, 0x4F],
        offset: 0,
        mime: "application/x-zoo",
        ext: "zoo",
        description: "ZOO Archive",
    },
    FileSignature {
        bytes: &[0x1F, 0x9D],
        offset: 0,
        mime: "application/x-compress",
        ext: "z",
        description: "UNIX Compress",
    },
    FileSignature {
        bytes: &[0x1F, 0xA0],
        offset: 0,
        mime: "application/x-compress",
        ext: "z",
        description: "UNIX Compress",
    },
    FileSignature {
        bytes: b"MSCF",
        offset: 0,
        mime: "application/vnd.ms-cab-compressed",
        ext: "cab",
        description: "Microsoft Cabinet",
    },
    FileSignature {
        bytes: b"ISc(",
        offset: 0,
        mime: "application/x-installshield",
        ext: "cab",
        description: "InstallShield Archive",
    },
    // Executables
    FileSignature {
        bytes: b"MZ",
        offset: 0,
        mime: "application/x-msdownload",
        ext: "exe",
        description: "Windows Executable",
    },
    FileSignature {
        bytes: &[0x7F, 0x45, 0x4C, 0x46],
        offset: 0,
        mime: "application/x-executable",
        ext: "elf",
        description: "Linux Executable",
    },
    FileSignature {
        bytes: &[0xCA, 0xFE, 0xBA, 0xBE],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Binary (32-bit)",
    },
    FileSignature {
        bytes: &[0xFE, 0xED, 0xFA, 0xCE],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Binary (32-bit reverse)",
    },
    FileSignature {
        bytes: &[0xFE, 0xED, 0xFA, 0xCF],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Binary (64-bit reverse)",
    },
    FileSignature {
        bytes: &[0xCE, 0xFA, 0xED, 0xFE],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Binary (32-bit)",
    },
    FileSignature {
        bytes: &[0xCF, 0xFA, 0xED, 0xFE],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Binary (64-bit)",
    },
    FileSignature {
        bytes: &[0xCA, 0xFE, 0xBA, 0xBF],
        offset: 0,
        mime: "application/x-mach-binary",
        ext: "mach",
        description: "Mach-O Fat Binary",
    },
    FileSignature {
        bytes: &[0x50, 0x4B, 0x03, 0x04, 0x14, 0x00, 0x08, 0x00],
        offset: 0,
        mime: "application/java-archive",
        ext: "jar",
        description: "Java Archive",
    },
    // Scripts
    FileSignature {
        bytes: b"#!/bin/bash",
        offset: 0,
        mime: "application/x-sh",
        ext: "sh",
        description: "Bash Script",
    },
    FileSignature {
        bytes: b"#!/bin/sh",
        offset: 0,
        mime: "application/x-sh",
        ext: "sh",
        description: "Shell Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env bash",
        offset: 0,
        mime: "application/x-sh",
        ext: "sh",
        description: "Bash Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env python",
        offset: 0,
        mime: "text/x-python",
        ext: "py",
        description: "Python Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/python",
        offset: 0,
        mime: "text/x-python",
        ext: "py",
        description: "Python Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env node",
        offset: 0,
        mime: "application/javascript",
        ext: "js",
        description: "Node.js Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env ruby",
        offset: 0,
        mime: "text/x-ruby",
        ext: "rb",
        description: "Ruby Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/ruby",
        offset: 0,
        mime: "text/x-ruby",
        ext: "rb",
        description: "Ruby Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env perl",
        offset: 0,
        mime: "text/x-perl",
        ext: "pl",
        description: "Perl Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/perl",
        offset: 0,
        mime: "text/x-perl",
        ext: "pl",
        description: "Perl Script",
    },
    FileSignature {
        bytes: b"#!/usr/bin/env php",
        offset: 0,
        mime: "text/x-php",
        ext: "php",
        description: "PHP Script",
    },
    FileSignature {
        bytes: b"<?php",
        offset: 0,
        mime: "text/x-php",
        ext: "php",
        description: "PHP Script",
    },
    // Databases
    FileSignature {
        bytes: b"SQLite format 3",
        offset: 0,
        mime: "application/x-sqlite3",
        ext: "sqlite",
        description: "SQLite Database",
    },
    FileSignature {
        bytes: &[0x00, 0x01, 0x00, 0x00],
        offset: 0,
        mime: "application/x-dbf",
        ext: "dbf",
        description: "dBase Database",
    },
    FileSignature {
        bytes: b"Standard Jet DB",
        offset: 0,
        mime: "application/x-msaccess",
        ext: "mdb",
        description: "Microsoft Access Database",
    },
    // Fonts
    FileSignature {
        bytes: &[0x00, 0x01, 0x00, 0x00, 0x00],
        offset: 0,
        mime: "font/ttf",
        ext: "ttf",
        description: "TrueType Font",
    },
    FileSignature {
        bytes: b"OTTO",
        offset: 0,
        mime: "font/otf",
        ext: "otf",
        description: "OpenType Font",
    },
    FileSignature {
        bytes: b"wOFF",
        offset: 0,
        mime: "font/woff",
        ext: "woff",
        description: "Web Open Font Format",
    },
    FileSignature {
        bytes: b"wOF2",
        offset: 0,
        mime: "font/woff2",
        ext: "woff2",
        description: "Web Open Font Format 2",
    },
    // Text & Markup
    FileSignature {
        bytes: b"{",
        offset: 0,
        mime: "application/json",
        ext: "json",
        description: "JSON File",
    },
    FileSignature {
        bytes: b"[",
        offset: 0,
        mime: "application/json",
        ext: "json",
        description: "JSON File",
    },
    FileSignature {
        bytes: b"<?xml",
        offset: 0,
        mime: "application/xml",
        ext: "xml",
        description: "XML File",
    },
    FileSignature {
        bytes: b"<html",
        offset: 0,
        mime: "text/html",
        ext: "html",
        description: "HTML File",
    },
    FileSignature {
        bytes: b"<!DOCTYPE html",
        offset: 0,
        mime: "text/html",
        ext: "html",
        description: "HTML5 File",
    },
    FileSignature {
        bytes: b"<!DOCTYPE HTML",
        offset: 0,
        mime: "text/html",
        ext: "html",
        description: "HTML File",
    },
    FileSignature {
        bytes: b"<HTML",
        offset: 0,
        mime: "text/html",
        ext: "html",
        description: "HTML File",
    },
    // Certificate & Crypto
    FileSignature {
        bytes: b"-----BEGIN CERTIFICATE",
        offset: 0,
        mime: "application/x-x509-ca-cert",
        ext: "pem",
        description: "PEM Certificate",
    },
    FileSignature {
        bytes: b"-----BEGIN RSA PRIVATE KEY",
        offset: 0,
        mime: "application/x-pem-file",
        ext: "pem",
        description: "PEM Private Key",
    },
    FileSignature {
        bytes: b"-----BEGIN PRIVATE KEY",
        offset: 0,
        mime: "application/x-pem-file",
        ext: "pem",
        description: "PEM Private Key",
    },
    FileSignature {
        bytes: &[0x30, 0x82],
        offset: 0,
        mime: "application/x-x509-ca-cert",
        ext: "der",
        description: "DER Certificate",
    },
    // Virtual Machines
    FileSignature {
        bytes: b"# Disk DescriptorFile",
        offset: 0,
        mime: "application/x-vmdk",
        ext: "vmdk",
        description: "VMware Virtual Disk",
    },
    FileSignature {
        bytes: b"<<<",
        offset: 0,
        mime: "application/x-vdi",
        ext: "vdi",
        description: "VirtualBox Virtual Disk",
    },
    FileSignature {
        bytes: b"conectix",
        offset: 0,
        mime: "application/x-vhd",
        ext: "vhd",
        description: "Virtual Hard Disk",
    },
    // Disk Images & Packages
    FileSignature {
        bytes: &[0xED, 0xAB, 0xEE, 0xDB],
        offset: 0,
        mime: "application/x-rpm",
        ext: "rpm",
        description: "RPM Package",
    },
    FileSignature {
        bytes: &[0x21, 0x3C, 0x61, 0x72, 0x63, 0x68, 0x3E],
        offset: 0,
        mime: "application/x-deb",
        ext: "deb",
        description: "Debian Package",
    },
    FileSignature {
        bytes: &[0x1F, 0x8B, 0x08, 0x00],
        offset: 0,
        mime: "application/x-apple-diskimage",
        ext: "dmg",
        description: "Apple Disk Image",
    },
    FileSignature {
        bytes: b"xar!",
        offset: 0,
        mime: "application/x-xar",
        ext: "pkg",
        description: "macOS Package",
    },
];

// =======================================================================
// INDEX
// =======================================================================

struct SignatureIndex {
    first_byte: HashMap<u8, Vec<&'static FileSignature>>,
    offset_sigs: Vec<&'static FileSignature>,
}

static INDEX: LazyLock<SignatureIndex> = LazyLock::new(|| {
    let mut first_byte: HashMap<u8, Vec<&'static FileSignature>> = HashMap::new();
    let mut offset_sigs = Vec::new();

    for sig in FILE_SIGNATURES {
        if sig.offset != 0 {
            offset_sigs.push(sig);
            continue;
        }
        if sig.bytes.is_empty() {
            continue;
        }
        first_byte.entry(sig.bytes[0]).or_default().push(sig);
    }

    SignatureIndex {
        first_byte,
        offset_sigs,
    }
});

// =======================================================================
// PUBLIC DETECT API
// =======================================================================

/// Deteksi tipe dari byte awal file (biasanya 512 byte pertama).
pub fn detect(data: &[u8]) -> DetectedType {
    if data.is_empty() {
        return DetectedType {
            mime: "application/octet-stream",
            ext: "",
            description: "Empty File",
        };
    }

    let candidates = INDEX
        .first_byte
        .get(&data[0])
        .map_or(&[] as &[&FileSignature], |v| v.as_slice());
    let all = candidates
        .iter()
        .copied()
        .chain(INDEX.offset_sigs.iter().copied());

    for sig in all {
        if data.len() < sig.offset + sig.bytes.len() {
            continue;
        }

        let matched = sig
            .bytes
            .iter()
            .enumerate()
            .all(|(i, b)| data[sig.offset + i] == *b);
        if !matched {
            continue;
        }

        // Special handling: WebP / AVI / WAV (semuanya container RIFF).
        // Container RIFF dipakai 3 format — kalau marker 4CC tidak cocok,
        // lanjut ke kandidat RIFF berikutnya (jangan langsung return).
        if sig.ext == "webp" || sig.ext == "avi" || sig.ext == "wav" {
            if data.len() < 12 {
                continue;
            }
            let fourcc = &data[8..12];
            if sig.ext == "webp" && fourcc == b"WEBP" {
                return DetectedType {
                    mime: sig.mime,
                    ext: sig.ext,
                    description: sig.description,
                };
            }
            if sig.ext == "avi" && fourcc.windows(3).any(|w| w == b"AVI") {
                return DetectedType {
                    mime: sig.mime,
                    ext: sig.ext,
                    description: sig.description,
                };
            }
            if sig.ext == "wav" && fourcc == b"WAVE" {
                return DetectedType {
                    mime: sig.mime,
                    ext: sig.ext,
                    description: sig.description,
                };
            }
            continue;
        }

        // Special handling: MKV vs WebM
        if sig.ext == "mkv" && data.len() >= 4 && data[0..4] == [0x1A, 0x45, 0xDF, 0xA3] {
            return if data.windows(4).any(|w| w == b"webm") {
                DetectedType {
                    mime: "video/webm",
                    ext: "webm",
                    description: "WebM Video",
                }
            } else {
                DetectedType {
                    mime: "video/x-matroska",
                    ext: "mkv",
                    description: "Matroska Video",
                }
            };
        }

        // ZIP-based: detect Office documents
        if sig.ext == "zip" && data.len() >= 30 {
            if let Some(office) = detect_office(data) {
                return office;
            }
            if data[..data.len().min(100)]
                .windows("AndroidManifest.xml".len())
                .any(|w| w == b"AndroidManifest.xml")
            {
                return DetectedType {
                    mime: "application/vnd.android.package-archive",
                    ext: "apk",
                    description: "Android Package",
                };
            }
        }

        // JAR detection
        if sig.ext == "jar"
            && data[..data.len().min(100)]
                .windows(b"META-INF/".len())
                .any(|w| w == b"META-INF/")
        {
            return DetectedType {
                mime: "application/java-archive",
                ext: "jar",
                description: "Java Archive",
            };
        }

        return DetectedType {
            mime: sig.mime,
            ext: sig.ext,
            description: sig.description,
        };
    }

    if is_text(data) {
        return DetectedType {
            mime: "text/plain",
            ext: "txt",
            description: "Plain Text File",
        };
    }

    DetectedType {
        mime: "application/octet-stream",
        ext: "",
        description: "Unknown Binary File",
    }
}

/// Deteksi tipe dari file di disk (baca 512 byte pertama).
pub fn detect_file(path: impl AsRef<Path>) -> VeloxResult<DetectedType> {
    let path = path.as_ref();
    let mut buf = [0u8; 512];
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(VeloxError::NotFound(path.to_path_buf()));
        }
        Err(e) => return Err(VeloxError::Io(e)),
    };
    use std::io::Read;
    let n = file.read(&mut buf).map_err(VeloxError::Io)?;
    Ok(detect(&buf[..n]))
}

fn detect_office(data: &[u8]) -> Option<DetectedType> {
    let search_end = data.len().min(512);
    let search = &data[..search_end];

    if search.windows(b"word/".len()).any(|w| w == b"word/") {
        return Some(DetectedType {
            mime: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            ext: "docx",
            description: "Microsoft Office Document",
        });
    }
    if search.windows(b"xl/".len()).any(|w| w == b"xl/") {
        return Some(DetectedType {
            mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ext: "xlsx",
            description: "Microsoft Office Document",
        });
    }
    if search.windows(b"ppt/".len()).any(|w| w == b"ppt/") {
        return Some(DetectedType {
            mime: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            ext: "pptx",
            description: "Microsoft Office Document",
        });
    }
    None
}

/// Validasi bahwa ekstensi nama file cocok dengan tipe hasil deteksi.
///
/// Kembalikan `None` kalau cocok (atau salah satu ekstensi kosong),
/// `Some(FileValidationError)` kalau tidak cocok.
pub fn validate_extension(filename: &str, detected: &DetectedType) -> Option<FileValidationError> {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if ext.is_empty() || detected.ext.is_empty() || ext == detected.ext {
        return None;
    }

    Some(FileValidationError {
        field: "path".into(),
        filename: filename.to_string(),
        message: format!(
            "Extension '{ext}' does not match detected type '{}'",
            detected.ext
        ),
        real_type: detected.ext.to_string(),
        real_mime: detected.mime.to_string(),
        allowed_types: vec![detected.ext.to_string()],
        allowed_mimes: vec![detected.mime.to_string()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn detect_png() {
        let dt = detect(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");
        assert_eq!(dt.ext, "png");
        assert_eq!(dt.mime, "image/png");
        assert!(dt.is_image());
    }

    #[test]
    fn detect_jpeg() {
        let dt = detect(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]);
        assert_eq!(dt.ext, "jpg");
        assert!(dt.is_image());
    }

    #[test]
    fn detect_gif() {
        assert_eq!(detect(b"GIF89a...").ext, "gif");
    }

    #[test]
    fn detect_mp4() {
        let mut data = [0u8; 32];
        data[4..8].copy_from_slice(b"ftyp");
        data[8..12].copy_from_slice(b"isom");
        let dt = detect(&data);
        assert_eq!(dt.ext, "mp4");
        assert!(dt.is_video());
    }

    #[test]
    fn detect_pdf() {
        let dt = detect(b"%PDF-1.7\n%...");
        assert_eq!(dt.ext, "pdf");
        assert!(dt.is_document());
    }

    #[test]
    fn detect_zip() {
        let dt = detect(&[0x50, 0x4B, 0x03, 0x04, 0x00, 0x00]);
        assert_eq!(dt.ext, "zip");
        assert!(dt.is_archive());
    }

    #[test]
    fn detect_exe_elf_dangerous() {
        let exe = detect(b"MZ\x90\x00");
        assert_eq!(exe.ext, "exe");
        assert!(exe.is_dangerous());

        let elf = detect(&[0x7F, 0x45, 0x4C, 0x46, 0x02, 0x01]);
        assert_eq!(elf.ext, "elf");
        assert!(elf.is_dangerous());
    }

    #[test]
    fn detect_webp_special_case() {
        let mut data = Vec::new();
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(b"WEBP");
        data.extend_from_slice(b"VP8 ");
        let dt = detect(&data);
        assert_eq!(dt.ext, "webp");
        assert!(dt.is_image());
    }

    #[test]
    fn detect_avi_special_case() {
        let mut data = Vec::new();
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(b"AVI ");
        let dt = detect(&data);
        assert_eq!(dt.ext, "avi");
        assert!(dt.is_video());
    }

    #[test]
    fn detect_wav_special_case() {
        let mut data = Vec::new();
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&[0, 0, 0, 0]);
        data.extend_from_slice(b"WAVE");
        let dt = detect(&data);
        assert_eq!(dt.ext, "wav");
        assert!(dt.is_audio());
    }

    #[test]
    fn detect_mkv_vs_webm() {
        let mkv = detect(&[0x1A, 0x45, 0xDF, 0xA3, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(mkv.ext, "mkv");
        assert!(mkv.is_video());

        let webm = detect(&[0x1A, 0x45, 0xDF, 0xA3, 0x00, 0x00, 0x00, 0x00, b'w', b'e', b'b', b'm']);
        assert_eq!(webm.ext, "webm");
    }

    #[test]
    fn detect_office_docx() {
        let mut data = Vec::new();
        data.extend_from_slice(&[0x50, 0x4B, 0x03, 0x04]);
        data.extend_from_slice(b"word/document.xml");
        data.resize(512, 0);
        let dt = detect(&data);
        assert_eq!(dt.ext, "docx");
        assert!(dt.is_document());
    }

    #[test]
    fn detect_apk() {
        let mut data = Vec::new();
        data.extend_from_slice(&[0x50, 0x4B, 0x03, 0x04]);
        data.extend_from_slice(b"AndroidManifest.xml");
        data.resize(512, 0);
        let dt = detect(&data);
        assert_eq!(dt.ext, "apk");
        assert!(dt.is_dangerous());
    }

    #[test]
    fn detect_text_fallback() {
        let dt = detect(b"hello world, this is plain text\nsecond line\n");
        assert_eq!(dt.ext, "txt");
        assert_eq!(dt.mime, "text/plain");
    }

    #[test]
    fn detect_unknown_binary() {
        let mut data = vec![0u8; 64];
        data[0] = 0x00;
        data[63] = 0xFF;
        let dt = detect(&data);
        assert_eq!(dt.ext, "");
        assert_eq!(dt.mime, "application/octet-stream");
    }

    #[test]
    fn detect_empty() {
        let dt = detect(&[]);
        assert_eq!(dt.ext, "");
        assert_eq!(dt.mime, "application/octet-stream");
        assert_eq!(dt.description, "Empty File");
    }

    #[test]
    fn validate_extension_match_and_mismatch() {
        let png = detect(b"\x89PNG\r\n\x1a\n");
        assert!(validate_extension("photo.png", &png).is_none());
        assert!(validate_extension("photo", &png).is_none());
        assert!(validate_extension("photo.bin", &png).is_some());
        let err = validate_extension("photo.jpg", &png).unwrap();
        assert!(err.message.contains("jpg"));
        assert_eq!(err.real_type, "png");
        assert_eq!(err.allowed_types, vec!["png"]);
    }

    #[test]
    fn detect_file_reads_disk() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("velox_detect_{}.png", std::process::id()));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR").unwrap();
        let dt = detect_file(&path).unwrap();
        assert_eq!(dt.ext, "png");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn detect_file_not_found() {
        let err = detect_file(std::env::temp_dir().join("velox_missing_file_xyz.bin")).unwrap_err();
        assert!(matches!(err, VeloxError::NotFound(_)));
    }
}
