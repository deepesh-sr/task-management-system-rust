use std::error::Error;

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::phc::SaltString};

pub fn hash_passowrd(password : &str)-> Result<String, Box<dyn Error>>{
    let salt = SaltString::generate(); 
    let hash = Argon2::default().hash_password_with_salt(password.as_bytes(),&salt.as_bytes())?;  
    Ok(hash.to_string())
}

pub fn verify_password ( password : &str , hash_password : &str)-> bool{


    let Ok(parsed_passowrd) = PasswordHash::new(hash_password) else{ 
        return false; 
    }; 

    Argon2::default().verify_password(password.as_bytes(), &parsed_passowrd).is_ok()
}