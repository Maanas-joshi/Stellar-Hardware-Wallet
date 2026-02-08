use esp_idf_svc::nvs::{EspNvs, EspNvsPartition, NvsDefault};
use esp_idf_sys::EspError;

const NAMESPACE: &str = "wallet";
const KEY_NAME: &str = "privkey";

pub fn load_key() -> Option<Vec<u8>> {
    let nvs_partition = match EspNvsPartition::<NvsDefault>::take() {
        Ok(p) => p,
        Err(_) => return None,
    };

    let nvs = match EspNvs::new(nvs_partition, NAMESPACE, true) {
        Ok(n) => n,
        Err(_) => return None,
    };

    let mut buf = [0u8; 32];
    match nvs.get_blob(KEY_NAME, &mut buf) {
        Ok(Some(_)) => Some(buf.to_vec()),
        _ => None,
    }
}

pub fn save_key(key: &[u8; 32]) {
    let nvs_partition = match EspNvsPartition::<NvsDefault>::take() {
        Ok(p) => p,
        Err(e) => {
            log::error!("nvs partition failed: {:?}", e);
            return;
        }
    };

    let mut nvs = match EspNvs::new(nvs_partition, NAMESPACE, true) {
        Ok(n) => n,
        Err(e) => {
            log::error!("nvs open failed: {:?}", e);
            return;
        }
    };

    if let Err(e) = nvs.set_blob(KEY_NAME, key) {
        log::error!("nvs write failed: {:?}", e);
    }
}
