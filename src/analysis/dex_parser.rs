// src/analysis/dex_parser.rs
use crate::analysis::{ClassInfo, MethodInfo, FieldInfo, MethodCall, CallType, Parameter};
use anyhow::{anyhow, Result};
use bytes::Bytes;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

pub struct DexParser {
    data: Bytes,
    strings: Vec<String>,
    types: Vec<String>,
}

#[repr(C)]
#[derive(Debug)]
pub struct DexHeader {
    pub magic: [u8; 8],
    pub checksum: u32,
    pub sha1: [u8; 20],
    pub file_size: u32,
    pub header_size: u32,
    pub endian_tag: u32,
    pub link_size: u32,
    pub link_off: u32,
    pub map_off: u32,
    pub string_ids_size: u32,
    pub string_ids_off: u32,
    pub type_ids_size: u32,
    pub type_ids_off: u32,
    pub proto_ids_size: u32,
    pub proto_ids_off: u32,
    pub field_ids_size: u32,
    pub field_ids_off: u32,
    pub method_ids_size: u32,
    pub method_ids_off: u32,
    pub class_defs_size: u32,
    pub class_defs_off: u32,
    pub data_size: u32,
    pub data_off: u32,
}

impl DexParser {
    pub fn new(data: Bytes) -> Result<Self> {
        if data.len() < 112 {
            return Err(anyhow!("Invalid DEX file: too small"));
        }

        // Validate magic
        if &data[0..3] != b"dex" {
            return Err(anyhow!("Not a valid DEX file"));
        }

        let mut parser = DexParser {
            data,
            strings: Vec::new(),
            types: Vec::new(),
        };

        parser.parse_strings()?;
        parser.parse_types()?;

        Ok(parser)
    }

    fn parse_strings(&mut self) -> Result<()> {
        let header = self.read_header()?;
        let string_ids_off = header.string_ids_off as usize;
        let string_ids_size = header.string_ids_size as usize;

        for i in 0..string_ids_size {
            let offset_pos = string_ids_off + (i * 4);
            if offset_pos + 4 > self.data.len() {
                break;
            }
            let str_offset = u32::from_le_bytes([
                self.data[offset_pos],
                self.data[offset_pos + 1],
                self.data[offset_pos + 2],
                self.data[offset_pos + 3],
            ]) as usize;

            if str_offset >= self.data.len() {
                continue;
            }

            // ULEB128 decode for string length
            let (len, len_size) = self.decode_uleb128(&self.data[str_offset..])?;
            let str_start = str_offset + len_size;
            let str_end = str_start + len as usize;

            if str_end <= self.data.len() {
                let string = String::from_utf8_lossy(&self.data[str_start..str_end])
                    .to_string();
                self.strings.push(string);
            }
        }

        Ok(())
    }

    fn parse_types(&mut self) -> Result<()> {
        let header = self.read_header()?;
        let type_ids_off = header.type_ids_off as usize;
        let type_ids_size = header.type_ids_size as usize;

        for i in 0..type_ids_size {
            let offset_pos = type_ids_off + (i * 4);
            if offset_pos + 4 > self.data.len() {
                break;
            }

            let string_idx = u32::from_le_bytes([
                self.data[offset_pos],
                self.data[offset_pos + 1],
                self.data[offset_pos + 2],
                self.data[offset_pos + 3],
            ]) as usize;

            if string_idx < self.strings.len() {
                self.types.push(self.strings[string_idx].clone());
            }
        }

        Ok(())
    }

    pub fn parse_classes(&self) -> Result<Vec<ClassInfo>> {
        let header = self.read_header()?;
        let class_defs_off = header.class_defs_off as usize;
        let class_defs_size = header.class_defs_size as usize;

        let mut classes = Vec::new();

        for i in 0..class_defs_size {
            let offset = class_defs_off + (i * 32);
            if offset + 32 > self.data.len() {
                break;
            }

            let class_idx = u32::from_le_bytes([
                self.data[offset],
                self.data[offset + 1],
                self.data[offset + 2],
                self.data[offset + 3],
            ]) as usize;

            let access_flags = u32::from_le_bytes([
                self.data[offset + 4],
                self.data[offset + 5],
                self.data[offset + 6],
                self.data[offset + 7],
            ]);

            let superclass_idx = u32::from_le_bytes([
                self.data[offset + 8],
                self.data[offset + 9],
                self.data[offset + 10],
                self.data[offset + 11],
            ]) as usize;

            let class_name = if class_idx < self.types.len() {
                self.types[class_idx].clone()
            } else {
                format!("Unknown_{}", i)
            };

            let super_class = if superclass_idx < self.types.len() {
                Some(self.types[superclass_idx].clone())
            } else {
                None
            };

            let (package, short_name) = Self::extract_package_name(&class_name);

            let class_info = ClassInfo {
                name: short_name,
                package,
                full_name: class_name,
                super_class,
                interfaces: Vec::new(),
                methods: Vec::new(),
                fields: Vec::new(),
                access_flags,
                is_abstract: (access_flags & 0x0400) != 0,
                is_interface: (access_flags & 0x0200) != 0,
                is_final: (access_flags & 0x0010) != 0,
                source_file: None,
                complexity_score: 0.0,
            };

            classes.push(class_info);
        }

        Ok(classes)
    }

    fn extract_package_name(full_name: &str) -> (String, String) {
        let name = full_name.trim_start_matches('L').trim_end_matches(';');
        if let Some(pos) = name.rfind('/') {
            let (pkg, short) = name.split_at(pos);
            (pkg.replace('/', "."), short[1..].to_string())
        } else {
            (String::new(), name.to_string())
        }
    }

    fn decode_uleb128(&self, data: &[u8]) -> Result<(usize, usize)> {
        let mut result = 0usize;
        let mut shift = 0;
        let mut size = 0;

        for &byte in data {
            size += 1;
            result |= ((byte & 0x7f) as usize) << shift;
            if (byte & 0x80) == 0 {
                break;
            }
            shift += 7;
        }

        Ok((result, size))
    }

    fn read_header(&self) -> Result<DexHeader> {
        if self.data.len() < 112 {
            return Err(anyhow!("Data too small for DEX header"));
        }

        Ok(DexHeader {
            magic: [
                self.data[0], self.data[1], self.data[2], self.data[3],
                self.data[4], self.data[5], self.data[6], self.data[7],
            ],
            checksum: u32::from_le_bytes([
                self.data[8], self.data[9], self.data[10], self.data[11],
            ]),
            sha1: {
                let mut sha1 = [0u8; 20];
                sha1.copy_from_slice(&self.data[12..32]);
                sha1
            },
            file_size: u32::from_le_bytes([
                self.data[32], self.data[33], self.data[34], self.data[35],
            ]),
            header_size: u32::from_le_bytes([
                self.data[36], self.data[37], self.data[38], self.data[39],
            ]),
            endian_tag: u32::from_le_bytes([
                self.data[40], self.data[41], self.data[42], self.data[43],
            ]),
            link_size: u32::from_le_bytes([
                self.data[44], self.data[45], self.data[46], self.data[47],
            ]),
            link_off: u32::from_le_bytes([
                self.data[48], self.data[49], self.data[50], self.data[51],
            ]),
            map_off: u32::from_le_bytes([
                self.data[52], self.data[53], self.data[54], self.data[55],
            ]),
            string_ids_size: u32::from_le_bytes([
                self.data[56], self.data[57], self.data[58], self.data[59],
            ]),
            string_ids_off: u32::from_le_bytes([
                self.data[60], self.data[61], self.data[62], self.data[63],
            ]),
            type_ids_size: u32::from_le_bytes([
                self.data[64], self.data[65], self.data[66], self.data[67],
            ]),
            type_ids_off: u32::from_le_bytes([
                self.data[68], self.data[69], self.data[70], self.data[71],
            ]),
            proto_ids_size: u32::from_le_bytes([
                self.data[72], self.data[73], self.data[74], self.data[75],
            ]),
            proto_ids_off: u32::from_le_bytes([
                self.data[76], self.data[77], self.data[78], self.data[79],
            ]),
            field_ids_size: u32::from_le_bytes([
                self.data[80], self.data[81], self.data[82], self.data[83],
            ]),
            field_ids_off: u32::from_le_bytes([
                self.data[84], self.data[85], self.data[86], self.data[87],
            ]),
            method_ids_size: u32::from_le_bytes([
                self.data[88], self.data[89], self.data[90], self.data[91],
            ]),
            method_ids_off: u32::from_le_bytes([
                self.data[92], self.data[93], self.data[94], self.data[95],
            ]),
            class_defs_size: u32::from_le_bytes([
                self.data[96], self.data[97], self.data[98], self.data[99],
            ]),
            class_defs_off: u32::from_le_bytes([
                self.data[100], self.data[101], self.data[102], self.data[103],
            ]),
            data_size: u32::from_le_bytes([
                self.data[104], self.data[105], self.data[106], self.data[107],
            ]),
            data_off: u32::from_le_bytes([
                self.data[108], self.data[109], self.data[110], self.data[111],
            ]),
        })
    }
}
