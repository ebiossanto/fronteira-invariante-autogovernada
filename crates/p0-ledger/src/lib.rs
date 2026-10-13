#![forbid(unsafe_code)]
//! Ledger de auditoria: trilha append-only encadeada por hash.
//!
//! Cada registro inclui `previous_hash` e `record_hash`, formando uma cadeia
//! de hash que permite detectar adulteração e verificar a integridade após
//! reinício. O ledger nunca participa da autorização — é apenas registro.
//!
//! # Formato do registro
//!
//! ```json
//! {"sequence":1,"previous_hash":"...","event_hash":"...","logical_time":0,"event":"observation","record_hash":"..."}
//! ```
//!
//! Onde:
//! - `event_hash = SHA256(event)`
//! - `record_hash = SHA256(sequence || previous_hash || event_hash || logical_time || event)`

use p0_domain::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditRecord {
    pub sequence: u64,
    pub previous_hash: Hash32,
    pub event_hash: Hash32,
    pub logical_time: LogicalTime,
    pub event: String,
    pub record_hash: Hash32,
}

impl AuditRecord {
    /// Computa o hash do evento.
    pub fn compute_event_hash(event: &str) -> Hash32 {
        let mut hasher = Sha256::new();
        hasher.update(event.as_bytes());
        hasher.finalize().into()
    }

    /// Computa o hash do registro (encadeamento).
    pub fn compute_record_hash(
        sequence: u64,
        previous_hash: &Hash32,
        event_hash: &Hash32,
        logical_time: &LogicalTime,
        event: &str,
    ) -> Hash32 {
        let mut hasher = Sha256::new();
        hasher.update(sequence.to_le_bytes());
        hasher.update(previous_hash);
        hasher.update(event_hash);
        hasher.update(logical_time.0.to_le_bytes());
        hasher.update(event.as_bytes());
        hasher.finalize().into()
    }

    /// Verifica a integridade deste registro (hash encadeado).
    pub fn verify(&self) -> bool {
        let event_hash = Self::compute_event_hash(&self.event);
        if event_hash != self.event_hash {
            return false;
        }
        let record_hash = Self::compute_record_hash(
            self.sequence,
            &self.previous_hash,
            &self.event_hash,
            &self.logical_time,
            &self.event,
        );
        record_hash == self.record_hash
    }
}

pub trait Ledger {
    fn append(&mut self, event: String, time: LogicalTime);
    fn records(&self) -> &[AuditRecord];
    /// Verifica a cadeia de hash completa.
    fn verify(&self) -> Result<(), &'static str>;
}

#[derive(Default)]
pub struct MemoryLedger {
    records: Vec<AuditRecord>,
}

impl MemoryLedger {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Ledger for MemoryLedger {
    fn append(&mut self, event: String, time: LogicalTime) {
        let sequence = self.records.len() as u64;
        let previous_hash = self.records.last().map_or([0u8; 32], |r| r.record_hash);
        let event_hash = AuditRecord::compute_event_hash(&event);
        let record_hash =
            AuditRecord::compute_record_hash(sequence, &previous_hash, &event_hash, &time, &event);
        self.records.push(AuditRecord {
            sequence,
            previous_hash,
            event_hash,
            logical_time: time,
            event,
            record_hash,
        });
    }

    fn records(&self) -> &[AuditRecord] {
        &self.records
    }

    fn verify(&self) -> Result<(), &'static str> {
        for (i, record) in self.records.iter().enumerate() {
            if record.sequence != i as u64 {
                return Err("sequência inválida");
            }
            if !record.verify() {
                return Err("hash do registro inválido");
            }
            if i > 0 {
                let prev = &self.records[i - 1];
                if record.previous_hash != prev.record_hash {
                    return Err("quebra na cadeia de hash");
                }
            }
        }
        Ok(())
    }
}

/// Ledger persistente: arquivo JSONL append-only com cadeia de hash.
///
/// Cada `append` escreve uma linha JSON no arquivo. O ledger pode ser
/// reaberto com [`FileLedger::open`], que verifica a cadeia existente antes
/// de continuar.
pub struct FileLedger {
    records: Vec<AuditRecord>,
    file: File,
}

impl FileLedger {
    /// Abre ou cria um ledger persistente. Se o arquivo já existe, carrega
    /// e verifica a cadeia antes de permitir novos appends.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path = path.as_ref();
        let mut records = Vec::new();

        if path.exists() {
            let file = File::open(path).map_err(|e| format!("abrir ledger: {e}"))?;
            let reader = BufReader::new(file);
            for (i, line) in reader.lines().enumerate() {
                let line = line.map_err(|e| format!("ler linha {i}: {e}"))?;
                if line.trim().is_empty() {
                    continue;
                }
                let record: AuditRecord =
                    serde_json::from_str(&line).map_err(|e| format!("linha {i}: {e}"))?;
                records.push(record);
            }
        }

        // Verifica a cadeia existente antes de continuar.
        let temp = MemoryLedger {
            records: records.clone(),
        };
        temp.verify()
            .map_err(|e| format!("ledger corrompido: {e}"))?;

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| format!("abrir ledger para escrita: {e}"))?;

        Ok(Self { records, file })
    }

    /// Retorna o caminho do arquivo (para exibição).
    pub fn record_count(&self) -> usize {
        self.records.len()
    }
}

impl Ledger for FileLedger {
    fn append(&mut self, event: String, time: LogicalTime) {
        let sequence = self.records.len() as u64;
        let previous_hash = self.records.last().map_or([0u8; 32], |r| r.record_hash);
        let event_hash = AuditRecord::compute_event_hash(&event);
        let record_hash =
            AuditRecord::compute_record_hash(sequence, &previous_hash, &event_hash, &time, &event);
        let record = AuditRecord {
            sequence,
            previous_hash,
            event_hash,
            logical_time: time,
            event,
            record_hash,
        };
        let json = serde_json::to_string(&record).expect("serializável");
        writeln!(self.file, "{json}").expect("escrever no ledger");
        self.file.flush().expect("flush do ledger");
        self.records.push(record);
    }

    fn records(&self) -> &[AuditRecord] {
        &self.records
    }

    fn verify(&self) -> Result<(), &'static str> {
        for (i, record) in self.records.iter().enumerate() {
            if record.sequence != i as u64 {
                return Err("sequência inválida");
            }
            if !record.verify() {
                return Err("hash do registro inválido");
            }
            if i > 0 {
                let prev = &self.records[i - 1];
                if record.previous_hash != prev.record_hash {
                    return Err("quebra na cadeia de hash");
                }
            }
        }
        Ok(())
    }
}

/// Verifica um arquivo de ledger sem abri-lo para escrita.
pub fn verify_ledger_file<P: AsRef<Path>>(path: P) -> Result<usize, String> {
    let file = File::open(path).map_err(|e| format!("abrir ledger: {e}"))?;
    let reader = BufReader::new(file);
    let mut records = Vec::new();
    for (i, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("ler linha {i}: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        let record: AuditRecord =
            serde_json::from_str(&line).map_err(|e| format!("linha {i}: {e}"))?;
        records.push(record);
    }
    let temp = MemoryLedger {
        records: records.clone(),
    };
    temp.verify()
        .map_err(|e| format!("ledger corrompido: {e}"))?;
    Ok(records.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_ledger_builds_valid_chain() {
        let mut ledger = MemoryLedger::new();
        ledger.append("observation".into(), LogicalTime(0));
        ledger.append("proposal".into(), LogicalTime(1));
        ledger.append("execute".into(), LogicalTime(2));
        assert_eq!(ledger.records().len(), 3);
        assert_eq!(ledger.verify(), Ok(()));
    }

    #[test]
    fn memory_ledger_detects_tampering() {
        let mut ledger = MemoryLedger::new();
        ledger.append("observation".into(), LogicalTime(0));
        ledger.append("proposal".into(), LogicalTime(1));
        // Adultera o evento sem recalcular o hash.
        ledger.records[1].event = "modified".into();
        assert!(ledger.verify().is_err());
    }

    #[test]
    fn file_ledger_persists_and_recovers() {
        let dir = std::env::temp_dir().join("p0_ledger_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ledger.jsonl");

        // Cria e escreve.
        {
            let mut ledger = FileLedger::open(&path).unwrap();
            ledger.append("observation".into(), LogicalTime(0));
            ledger.append("proposal".into(), LogicalTime(1));
            assert_eq!(ledger.verify(), Ok(()));
        }

        // Reabre e verifica recuperação.
        {
            let mut ledger = FileLedger::open(&path).unwrap();
            assert_eq!(ledger.records().len(), 2);
            assert_eq!(ledger.verify(), Ok(()));
            // Continua a cadeia.
            ledger.append("execute".into(), LogicalTime(2));
            assert_eq!(ledger.records().len(), 3);
            assert_eq!(ledger.verify(), Ok(()));
        }

        // Verifica arquivo diretamente.
        let count = verify_ledger_file(&path).unwrap();
        assert_eq!(count, 3);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_ledger_detects_external_tampering() {
        let dir = std::env::temp_dir().join("p0_ledger_tamper_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ledger.jsonl");

        {
            let mut ledger = FileLedger::open(&path).unwrap();
            ledger.append("observation".into(), LogicalTime(0));
            ledger.append("proposal".into(), LogicalTime(1));
        }

        // Adultera o arquivo externamente.
        let content = std::fs::read_to_string(&path).unwrap();
        let tampered = content.replace("observation", "hacked");
        std::fs::write(&path, tampered).unwrap();

        // Abertura deve falhar.
        assert!(FileLedger::open(&path).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_hash_is_deterministic() {
        let h1 =
            AuditRecord::compute_record_hash(0, &[0u8; 32], &[1u8; 32], &LogicalTime(42), "test");
        let h2 =
            AuditRecord::compute_record_hash(0, &[0u8; 32], &[1u8; 32], &LogicalTime(42), "test");
        assert_eq!(h1, h2);
    }
}
