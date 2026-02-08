use base64::{Engine, engine::general_purpose::STANDARD as B64};

pub struct TxInfo {
    pub operation: String,
    pub amount: String,
    pub destination: String,
    pub destination_short: String,
    pub memo: Option<String>,
}

pub fn parse_tx(xdr_b64: &str) -> Result<TxInfo, String> {
    let bytes = B64.decode(xdr_b64).map_err(|_| "base64 decode failed smh")?;

    if bytes.len() < 100 {
        return Err("tx too small, this aint right".into());
    }

    // xdr is a pain in the ass but lets do minimal parsing
    // stellar tx envelope structure is nasty
    let mut cursor = XdrCursor::new(&bytes);

    // skip envelope type (4 bytes of who cares)
    cursor.skip(4)?;

    // source account - 36 bytes (type + key)
    let _src_type = cursor.read_u32()?;
    let _src_key = cursor.read_bytes(32)?;

    // fee
    let fee = cursor.read_u32()?;

    // sequence number
    let _seq = cursor.read_i64()?;

    // preconditions (this shit is variable, fml)
    let precond_type = cursor.read_u32()?;
    match precond_type {
        0 => {} // none, thank god
        1 => { cursor.skip(8)?; } // time bounds
        2 => {
            // precond v2, skip all this garbage
            cursor.skip(8)?; // time
            cursor.skip(8)?; // ledger
            cursor.skip(4)?; // min seq
            cursor.skip(4)?; // min seq age
            cursor.skip(4)?; // min seq ledger gap
            let extra_len = cursor.read_u32()?;
            cursor.skip(extra_len as usize * 4)?;
        }
        _ => return Err("unknown precond type wtf".into()),
    }

    // memo
    let memo_type = cursor.read_u32()?;
    let memo = match memo_type {
        0 => None,
        1 => {
            let len = cursor.read_u32()? as usize;
            let txt = cursor.read_bytes(len)?;
            cursor.align4();
            Some(String::from_utf8_lossy(&txt).to_string())
        }
        _ => None, // other memo types, dont care rn
    };

    // operations array length
    let op_count = cursor.read_u32()?;
    if op_count == 0 {
        return Err("no operations, empty tx".into());
    }

    // parse first operation only (good enough for demo)
    let has_source = cursor.read_u32()? != 0;
    if has_source {
        cursor.skip(36)?; // skip source account
    }

    let op_type = cursor.read_u32()?;

    let (operation, amount, destination) = match op_type {
        0 => parse_create_account(&mut cursor)?,
        1 => parse_payment(&mut cursor)?,
        2 => parse_path_payment_strict_receive(&mut cursor)?,
        13 => parse_path_payment_strict_send(&mut cursor)?,
        _ => (format!("OP TYPE {}", op_type), "?".into(), "?".into()),
    };

    let dest_short = if destination.len() > 12 {
        format!("{}...{}", &destination[..6], &destination[destination.len()-6..])
    } else {
        destination.clone()
    };

    Ok(TxInfo {
        operation,
        amount: format!("{} (fee: {})", amount, fee),
        destination,
        destination_short: format!("To: {}", dest_short),
        memo,
    })
}

fn parse_create_account(cursor: &mut XdrCursor) -> Result<(String, String, String), String> {
    let _dest_type = cursor.read_u32()?;
    let dest_key = cursor.read_bytes(32)?;
    let amount = cursor.read_i64()?;

    let dest_addr = pubkey_to_address(&dest_key);
    let xlm = stroops_to_xlm(amount);

    Ok(("CREATE ACCOUNT".into(), xlm, dest_addr))
}

fn parse_payment(cursor: &mut XdrCursor) -> Result<(String, String, String), String> {
    let _dest_type = cursor.read_u32()?;
    let dest_key = cursor.read_bytes(32)?;

    // asset
    let asset_type = cursor.read_u32()?;
    let asset_name = match asset_type {
        0 => "XLM".to_string(),
        1 => {
            let code = cursor.read_bytes(4)?;
            cursor.skip(36)?; // issuer
            String::from_utf8_lossy(&code).trim_end_matches('\0').to_string()
        }
        2 => {
            let code = cursor.read_bytes(12)?;
            cursor.skip(36)?;
            String::from_utf8_lossy(&code).trim_end_matches('\0').to_string()
        }
        _ => "???".to_string(),
    };

    let amount = cursor.read_i64()?;
    let dest_addr = pubkey_to_address(&dest_key);
    let display_amt = format!("{} {}", stroops_to_xlm(amount), asset_name);

    Ok(("PAYMENT".into(), display_amt, dest_addr))
}

fn parse_path_payment_strict_receive(cursor: &mut XdrCursor) -> Result<(String, String, String), String> {
    // send asset
    skip_asset(cursor)?;
    let _send_max = cursor.read_i64()?;

    // destination
    let _dest_type = cursor.read_u32()?;
    let dest_key = cursor.read_bytes(32)?;

    // dest asset
    let asset_name = read_asset_name(cursor)?;
    let amount = cursor.read_i64()?;

    let dest_addr = pubkey_to_address(&dest_key);
    let display_amt = format!("{} {}", stroops_to_xlm(amount), asset_name);

    Ok(("PATH PAYMENT".into(), display_amt, dest_addr))
}

fn parse_path_payment_strict_send(cursor: &mut XdrCursor) -> Result<(String, String, String), String> {
    let asset_name = read_asset_name(cursor)?;
    let amount = cursor.read_i64()?;

    let _dest_type = cursor.read_u32()?;
    let dest_key = cursor.read_bytes(32)?;

    skip_asset(cursor)?; // dest asset
    let _dest_min = cursor.read_i64()?;

    let dest_addr = pubkey_to_address(&dest_key);
    let display_amt = format!("{} {}", stroops_to_xlm(amount), asset_name);

    Ok(("PATH PAYMENT".into(), display_amt, dest_addr))
}

fn skip_asset(cursor: &mut XdrCursor) -> Result<(), String> {
    let t = cursor.read_u32()?;
    match t {
        0 => Ok(()),
        1 => { cursor.skip(4 + 36)?; Ok(()) }
        2 => { cursor.skip(12 + 36)?; Ok(()) }
        _ => Err("bad asset type".into()),
    }
}

fn read_asset_name(cursor: &mut XdrCursor) -> Result<String, String> {
    let t = cursor.read_u32()?;
    Ok(match t {
        0 => "XLM".to_string(),
        1 => {
            let code = cursor.read_bytes(4)?;
            cursor.skip(36)?;
            String::from_utf8_lossy(&code).trim_end_matches('\0').to_string()
        }
        2 => {
            let code = cursor.read_bytes(12)?;
            cursor.skip(36)?;
            String::from_utf8_lossy(&code).trim_end_matches('\0').to_string()
        }
        _ => "???".to_string(),
    })
}

fn stroops_to_xlm(stroops: i64) -> String {
    let whole = stroops / 10_000_000;
    let frac = (stroops % 10_000_000).abs();
    if frac == 0 {
        format!("{}", whole)
    } else {
        format!("{}.{:07}", whole, frac).trim_end_matches('0').to_string()
    }
}

fn pubkey_to_address(raw: &[u8]) -> String {
    let mut payload = vec![6 << 3];
    payload.extend_from_slice(raw);
    let checksum = crc16(&payload);
    payload.push((checksum & 0xFF) as u8);
    payload.push((checksum >> 8) as u8);
    base32_encode(&payload)
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for byte in data {
        crc ^= (*byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn base32_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut result = String::new();
    let mut bits = 0u32;
    let mut bit_count = 0;
    for &byte in data {
        bits = (bits << 8) | byte as u32;
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            let idx = ((bits >> bit_count) & 0x1F) as usize;
            result.push(ALPHABET[idx] as char);
        }
    }
    if bit_count > 0 {
        let idx = ((bits << (5 - bit_count)) & 0x1F) as usize;
        result.push(ALPHABET[idx] as char);
    }
    result
}

struct XdrCursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> XdrCursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn skip(&mut self, n: usize) -> Result<(), String> {
        if self.pos + n > self.data.len() {
            return Err("xdr underflow holy shit".into());
        }
        self.pos += n;
        Ok(())
    }

    fn read_bytes(&mut self, n: usize) -> Result<Vec<u8>, String> {
        if self.pos + n > self.data.len() {
            return Err("xdr underflow bruh".into());
        }
        let bytes = self.data[self.pos..self.pos+n].to_vec();
        self.pos += n;
        Ok(bytes)
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i64(&mut self) -> Result<i64, String> {
        let b = self.read_bytes(8)?;
        Ok(i64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    fn align4(&mut self) {
        let rem = self.pos % 4;
        if rem != 0 {
            self.pos += 4 - rem;
        }
    }
}
