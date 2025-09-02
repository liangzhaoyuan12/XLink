use rand::{Rng,thread_rng};
use base64::{engine::general_purpose::URL_SAFE, Engine};

pub fn get_random_state() -> String {

    let mut buffer = [0u8;64];
    thread_rng().fill(&mut buffer);
    return URL_SAFE.encode(buffer);
    
}