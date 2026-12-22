#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Task {
    pub id: u64,
    pub description: String,
    pub deadline: u64,  // Unix timestamp in seconds.
    pub status: Symbol, // PENDING, DONE, or EXPIRED.
}

#[contract]
pub struct SchedulerContract;

#[contractimpl]
impl SchedulerContract {
    /// Create a task with a deadline strictly later than the current ledger timestamp.
    pub fn add_schedule(env: Env, id: u64, description: String, deadline: u64) {
        let key = (symbol_short!("TASK"), id);

        if deadline <= env.ledger().timestamp() {
            panic!("Deadline harus di masa depan");
        }

        if env.storage().persistent().has(&key) {
            panic!("ID tugas sudah dipakai");
        }

        let task = Task {
            id,
            description,
            deadline,
            status: symbol_short!("PENDING"),
        };

        env.storage().persistent().set(&key, &task);
    }

    /// Complete a pending task and record whether it met its deadline.
    pub fn complete_task(env: Env, id: u64) {
        let key = (symbol_short!("TASK"), id);
        let mut task: Task = env
            .storage()
            .persistent()
            .get(&key)
            .expect("Tugas tidak ditemukan");

        if task.status != symbol_short!("PENDING") {
            panic!("Tugas sudah diselesaikan");
        }

        if env.ledger().timestamp() > task.deadline {
            task.status = symbol_short!("EXPIRED");
        } else {
            task.status = symbol_short!("DONE");
        }

        env.storage().persistent().set(&key, &task);
    }

    /// Return a task by its numeric identifier.
    pub fn get_schedule(env: Env, id: u64) -> Task {
        let key = (symbol_short!("TASK"), id);
        env.storage()
            .persistent()
            .get(&key)
            .expect("Jadwal tidak ditemukan")
    }
}

#[cfg(test)]
mod test;
