use wasm_bindgen::prelude::*;
use sha2::{Sha256, Digest};
use serde::{Deserialize, Serialize};
use rand::Rng;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Challenge {
    timestamp: u64,
    difficulty: u32,
    random_string: String,
}

#[derive(Serialize, Deserialize)]
pub struct Solution {
    challenge: Challenge,
    nonce: u64,
}

#[wasm_bindgen]
pub struct PoWAuthenticator {
    challenge: Option<Challenge>,
}

#[wasm_bindgen]
impl PoWAuthenticator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> PoWAuthenticator {
        PoWAuthenticator { challenge: None }
    }

    #[wasm_bindgen]
    pub fn generate_challenge(&mut self, difficulty: u32) -> Result<JsValue, JsValue> {
        let timestamp = js_sys::Date::now() as u64;
        let random_string: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(16)
            .map(char::from)
            .collect();
        
        let challenge = Challenge {
            timestamp,
            difficulty,
            random_string,
        };
        
        self.challenge = Some(challenge.clone());
        
        serde_wasm_bindgen::to_value(&challenge)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }

    #[wasm_bindgen]
    pub fn solve_challenge(&self, max_iterations: u32) -> Result<JsValue, JsValue> {
        let challenge = self.challenge.as_ref()
            .ok_or_else(|| JsValue::from_str("No challenge generated"))?;
        
        let max_iterations = max_iterations as u64;
        
        for nonce in 0..max_iterations {
            if self.verify_nonce(challenge, nonce) {
                let solution = Solution {
                    challenge: challenge.clone(),
                    nonce,
                };
                return serde_wasm_bindgen::to_value(&solution)
                    .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)));
            }
        }
        
        Err(JsValue::from_str("No solution found within max iterations"))
    }

    #[wasm_bindgen]
    pub fn verify_solution(&self, solution_js: &JsValue) -> Result<bool, JsValue> {
        let solution: Solution = serde_wasm_bindgen::from_value(solution_js.clone())
            .map_err(|e| JsValue::from_str(&format!("Deserialization error: {}", e)))?;
        
        let current_time = js_sys::Date::now() as u64;
        let max_age = 300000; // 5 minutes in milliseconds
        
        if current_time - solution.challenge.timestamp > max_age {
            return Ok(false);
        }
        
        Ok(self.verify_nonce(&solution.challenge, solution.nonce))
    }

    fn verify_nonce(&self, challenge: &Challenge, nonce: u64) -> bool {
        let challenge_string = format!("{}:{}:{}:{}", 
            challenge.timestamp, 
            challenge.difficulty, 
            challenge.random_string, 
            nonce
        );
        
        let mut hasher = Sha256::new();
        hasher.update(challenge_string.as_bytes());
        let result = hasher.finalize();
        
        let hex_string = hex::encode(&result);
        let required_zeros = challenge.difficulty as usize;
        
        if hex_string.len() < required_zeros {
            return false;
        }
        
        hex_string.chars().take(required_zeros).all(|c| c == '0')
    }

    #[wasm_bindgen]
    pub fn get_current_challenge(&self) -> Result<JsValue, JsValue> {
        match &self.challenge {
            Some(challenge) => serde_wasm_bindgen::to_value(challenge)
                .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e))),
            None => Err(JsValue::from_str("No challenge generated"))
        }
    }
}

// Utility function for hex encoding
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        use std::fmt::Write;
        let mut s = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            write!(&mut s, "{:02x}", b).unwrap();
        }
        s
    }
}
