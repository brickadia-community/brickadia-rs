mod read;
mod write;
pub(crate) use read::*;
pub(crate) use write::*;

#[cfg(test)]
mod tests {
    use super::*;
    use bitstream_io::{BitRead, BitReader, BitWrite, BitWriter, LittleEndian};
    use std::io::{Cursor, ErrorKind};

    #[test]
    fn string_wire_format() {
        let cases: &[(&str, &[u8])] = &[
            ("", &[0, 0, 0, 0]),
            ("a", &[2, 0, 0, 0, b'a', 0]),
            ("é", &[0xfe, 0xff, 0xff, 0xff, 0xe9, 0, 0, 0]),
            // Owner display name in a save written by Brickadia (#4).
            ("三少", &[0xfd, 0xff, 0xff, 0xff, 9, 0x4e, 0x11, 0x5c, 0, 0]),
            ("😀", &[0xfd, 0xff, 0xff, 0xff, 0x3d, 0xd8, 0, 0xde, 0, 0]),
        ];

        for &(name, expected) in cases {
            let mut bytes = Vec::new();
            bytes.write_string(name.to_owned()).unwrap();
            assert_eq!(bytes, expected);
            let mut bits = Vec::new();
            let mut writer = BitWriter::<_, LittleEndian>::new(&mut bits);
            writer.write_string(name.to_owned()).unwrap();
            writer.byte_align().unwrap();
            assert_eq!(bits, expected);

            let mut cursor = Cursor::new(expected);
            assert_eq!(cursor.read_string().unwrap(), name);
            assert_eq!(cursor.position() as usize, expected.len());
            let mut reader = BitReader::<_, LittleEndian>::new(expected);
            assert_eq!(reader.read_string().unwrap(), name);
        }
    }

    #[test]
    fn unaligned_string_preserves_following_field() {
        let mut bytes = Vec::new();
        let mut writer = BitWriter::<_, LittleEndian>::new(&mut bytes);
        writer.write_bit(true).unwrap();
        writer.write_string("é😀\0".into()).unwrap();
        writer.write_i32(7).unwrap();
        writer.byte_align().unwrap();

        let mut reader = BitReader::<_, LittleEndian>::new(bytes.as_slice());
        assert!(reader.read_bit().unwrap());
        assert_eq!(reader.read_string().unwrap(), "é😀\0");
        assert_eq!(reader.read_i32_le().unwrap(), 7);
    }

    #[test]
    fn reject_invalid_wide_strings() {
        for (bytes, kind) in [
            (i32::MIN.to_le_bytes().as_slice(), ErrorKind::InvalidData),
            (
                &[0xfe, 0xff, 0xff, 0xff, 0xe9, 0, 0],
                ErrorKind::UnexpectedEof,
            ),
            (&[0xff, 0xff, 0xff, 0xff, 1, 0], ErrorKind::InvalidData),
            (
                &[0xfe, 0xff, 0xff, 0xff, 0, 0xd8, 0, 0],
                ErrorKind::InvalidData,
            ),
        ] {
            assert_eq!(Cursor::new(bytes).read_string().unwrap_err().kind(), kind);
            let mut reader = BitReader::<_, LittleEndian>::new(bytes);
            assert_eq!(reader.read_string().unwrap_err().kind(), kind);
        }
    }
}
