use std::fs::File;
use std::io::{self, BufRead, BufReader};

pub fn for_each_filled_buf<F>(buf_reader: &mut BufReader<File>, mut f: F) -> io::Result<()>
where
    F: FnMut(&[u8])
{
    loop {
        let buf = buf_reader.fill_buf()?;
        if buf.is_empty() { break; }

        f(&buf);

        let len = buf.len();
        buf_reader.consume(len);
    }
    Ok(())
}
