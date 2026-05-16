use std::io::{Read, Cursor};
use aes::Aes256;
use cbc::cipher::{BlockDecryptMut, KeyIvInit};
use sha2::{Sha512, Digest};
use base64::{Engine, engine::general_purpose::STANDARD};
use byteorder::{LittleEndian, ReadBytesExt};
use log::info;

type Aes256CbcDec = cbc::Decryptor<Aes256>;

#[derive(Debug)]
pub struct EncryptionInfo {
    pub cipher_algorithm: String,
    pub cipher_provider: String,
    pub hash_algorithm: String,
    pub salt_value: Vec<u8>,
    pub spin_count: u32,
    pub key_value: Vec<u8>,
    pub block_size: u32,
    pub key_bits: u32,
}

pub fn is_encrypted<R: Read + std::io::Seek>(archive: &mut zip::ZipArchive<R>) -> bool {
    archive.by_name("EncryptionInfo").is_ok()
}

pub fn decrypt_file<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    password: &str,
) -> Result<Vec<u8>, String> {
    info!("Descifrando archivo con contraseña proporcionada");

    let enc_info_data = {
        let mut enc_info_file = archive.by_name("EncryptionInfo")
            .map_err(|e| format!("No se encontró EncryptionInfo: {}", e))?;
        let mut data = Vec::new();
        enc_info_file.read_to_end(&mut data)
            .map_err(|e| format!("Error al leer EncryptionInfo: {}", e))?;
        data
    };

    let info = parse_encryption_info(&enc_info_data)?;

    let enc_pkg_data = {
        let mut enc_pkg_file = archive.by_name("EncryptedPackage")
            .map_err(|e| format!("No se encontró EncryptedPackage: {}", e))?;
        let mut data = Vec::new();
        enc_pkg_file.read_to_end(&mut data)
            .map_err(|e| format!("Error al leer EncryptedPackage: {}", e))?;
        data
    };

    let decrypted = decrypt_package(&enc_pkg_data, &info, password)?;

    Ok(decrypted)
}

fn parse_encryption_info(data: &[u8]) -> Result<EncryptionInfo, String> {
    let mut cursor = Cursor::new(data);

    let major = cursor.read_u32::<LittleEndian>()
        .map_err(|e| format!("Error al leer versión: {}", e))?;
    let _minor = cursor.read_u32::<LittleEndian>()
        .map_err(|e| format!("Error al leer versión: {}", e))?;

    if major != 4 {
        return Err(format!("Versión de cifrado no soportada: {}. Solo se soporta Agile (4)", major));
    }

    let xml_len = cursor.read_u32::<LittleEndian>()
        .map_err(|e| format!("Error al leer longitud XML: {}", e))?;

    let mut xml_data = vec![0u8; xml_len as usize];
    cursor.read_exact(&mut xml_data)
        .map_err(|e| format!("Error al leer XML: {}", e))?;

    let xml_str = String::from_utf8_lossy(&xml_data);
    parse_agile_xml(&xml_str)
}

fn parse_agile_xml(xml: &str) -> Result<EncryptionInfo, String> {
    let mut reader = quick_xml::Reader::from_str(xml);

    let mut info = EncryptionInfo {
        cipher_algorithm: String::new(),
        cipher_provider: String::new(),
        hash_algorithm: String::new(),
        salt_value: Vec::new(),
        spin_count: 0,
        key_value: Vec::new(),
        block_size: 256,
        key_bits: 256,
    };

    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Empty(ref e)) => {
                let name = e.name();
                if name.as_ref() == b"keyData" {
                    if let Ok(v) = e.try_get_attribute("saltValue") {
                        if let Some(attr) = v {
                            info.salt_value = STANDARD.decode(&attr.value)
                                .map_err(|e| format!("Error al decodificar salt: {}", e))?;
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("spinCount") {
                        if let Some(attr) = v {
                            info.spin_count = String::from_utf8_lossy(&attr.value)
                                .parse().unwrap_or(100000);
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("blockSize") {
                        if let Some(attr) = v {
                            info.block_size = String::from_utf8_lossy(&attr.value)
                                .parse().unwrap_or(256);
                        }
                    }
                } else if name.as_ref() == b"keyEncryptor" {
                    if let Ok(v) = e.try_get_attribute("algorithmClass") {
                        if let Some(attr) = v {
                            info.cipher_provider = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                }
            }
            Ok(quick_xml::events::Event::Start(ref e)) => {
                let name = e.name();
                if name.as_ref() == b"dataIntegrity" {
                    if let Ok(v) = e.try_get_attribute("cipherAlgorithm") {
                        if let Some(attr) = v {
                            info.cipher_algorithm = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("hashAlgorithm") {
                        if let Some(attr) = v {
                            info.hash_algorithm = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                } else if name.as_ref() == b"encryptedKey" {
                    if let Ok(v) = e.try_get_attribute("encryptedKeyValue") {
                        if let Some(attr) = v {
                            info.key_value = STANDARD.decode(&attr.value)
                                .map_err(|e| format!("Error al decodificar key: {}", e))?;
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("saltValue") {
                        if let Some(attr) = v {
                            info.salt_value = STANDARD.decode(&attr.value)
                                .map_err(|e| format!("Error al decodificar salt: {}", e))?;
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("spinCount") {
                        if let Some(attr) = v {
                            info.spin_count = String::from_utf8_lossy(&attr.value)
                                .parse().unwrap_or(100000);
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("cipherAlgorithm") {
                        if let Some(attr) = v {
                            info.cipher_algorithm = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                    if let Ok(v) = e.try_get_attribute("hashAlgorithm") {
                        if let Some(attr) = v {
                            info.hash_algorithm = String::from_utf8_lossy(&attr.value).to_string();
                        }
                    }
                }
            }
            Ok(quick_xml::events::Event::Eof) => break,
            Err(e) => return Err(format!("Error al parsear XML: {}", e)),
            _ => {}
        }
        buf.clear();
    }

    if info.salt_value.is_empty() {
        return Err("No se encontró saltValue en EncryptionInfo".to_string());
    }

    Ok(info)
}

fn decrypt_package(
    encrypted_data: &[u8],
    info: &EncryptionInfo,
    password: &str,
) -> Result<Vec<u8>, String> {
    let key = derive_key(password, &info.salt_value, info.spin_count)?;

    let encrypted_key = decrypt_key_value(&info.key_value, &key, &info.salt_value)?;

    let file_size = (&encrypted_data[0..4]).try_into()
        .map_err(|_| "Error al leer tamaño del archivo")?;
    let file_size = u32::from_le_bytes(file_size) as usize;

    let package_salt = &encrypted_data[4..20];
    let encrypted_content = &encrypted_data[20..];

    let package_key = derive_package_key(&encrypted_key, package_salt)?;

    let decrypted = decrypt_content(encrypted_content, &package_key, package_salt, file_size)?;

    Ok(decrypted)
}

fn derive_key(password: &str, salt: &[u8], spin_count: u32) -> Result<Vec<u8>, String> {
    let mut hash = Sha512::new();
    hash.update(salt);
    hash.update(password.as_bytes());
    let h0 = hash.finalize();

    let mut dk = h0.to_vec();

    for i in 0..spin_count {
        let mut hash = Sha512::new();
        let iter_bytes = (i as u32).to_le_bytes();
        hash.update(&iter_bytes);
        hash.update(&dk);
        dk = hash.finalize().to_vec();
    }

    let mut hash = Sha512::new();
    hash.update(&dk);
    hash.update(&[0x14u8; 4]);
    let final_hash = hash.finalize();

    Ok(final_hash.to_vec())
}

fn decrypt_key_value(
    encrypted_key: &[u8],
    key: &[u8],
    salt: &[u8],
) -> Result<Vec<u8>, String> {
    let aes_key = &key[0..32];
    let iv = &salt[0..16];

    let cipher = Aes256CbcDec::new(aes_key.into(), iv.into());

    let mut decrypted = encrypted_key.to_vec();
    if decrypted.len() % 16 != 0 {
        return Err("Longitud de clave cifrada inválida".to_string());
    }

    let result = cipher.decrypt_padded_mut::<cbc::cipher::block_padding::Pkcs7>(&mut decrypted)
        .map_err(|e| format!("Error al descifrar clave: {}", e))?;

    Ok(result.to_vec())
}

fn derive_package_key(encrypted_key: &[u8], salt: &[u8]) -> Result<Vec<u8>, String> {
    let mut hash = Sha512::new();
    hash.update(encrypted_key);
    hash.update(salt);
    let h0 = hash.finalize();

    let mut dk = h0.to_vec();

    for i in 0u32..50000 {
        let mut hash = Sha512::new();
        let iter_bytes = i.to_le_bytes();
        hash.update(&iter_bytes);
        hash.update(&dk);
        dk = hash.finalize().to_vec();
    }

    let mut hash = Sha512::new();
    hash.update(&dk);
    hash.update(&[0x14u8; 4]);
    let final_hash = hash.finalize();

    Ok(final_hash.to_vec())
}

fn decrypt_content(
    encrypted: &[u8],
    key: &[u8],
    salt: &[u8],
    file_size: usize,
) -> Result<Vec<u8>, String> {
    let aes_key = &key[0..32];
    let iv = &salt[0..16];

    let cipher = Aes256CbcDec::new(aes_key.into(), iv.into());

    let mut decrypted = encrypted.to_vec();
    if decrypted.len() % 16 != 0 {
        return Err("Longitud de contenido cifrado inválida".to_string());
    }

    let result = cipher.decrypt_padded_mut::<cbc::cipher::block_padding::Pkcs7>(&mut decrypted)
        .map_err(|e| format!("Error al descifrar contenido: {}", e))?;

    let mut output = result.to_vec();
    output.truncate(file_size);

    Ok(output)
}
