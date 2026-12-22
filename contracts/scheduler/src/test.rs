use super::*;
use soroban_sdk::{symbol_short, testutils::Ledger, Address, Env, String};

fn setup() -> (Env, Address) {
    let env = Env::default();
    env.ledger().set_timestamp(100);
    let contract_id = env.register(SchedulerContract, ());
    (env, contract_id)
}

fn add(env: &Env, contract_id: &Address, id: u64, deadline: u64) {
    let client = SchedulerContractClient::new(env, contract_id);
    client.add_schedule(&id, &String::from_str(env, "Task"), &deadline);
}

#[test]
fn add_stores_pending_task() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);

    let client = SchedulerContractClient::new(&env, &contract_id);
    assert_eq!(client.get_schedule(&1).status, symbol_short!("PENDING"));
}

#[test]
fn complete_at_deadline_is_done() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);
    env.ledger().set_timestamp(200);

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&1);

    assert_eq!(client.get_schedule(&1).status, symbol_short!("DONE"));
}

#[test]
fn complete_after_deadline_is_expired() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);
    env.ledger().set_timestamp(201);

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&1);

    assert_eq!(client.get_schedule(&1).status, symbol_short!("EXPIRED"));
}

#[test]
#[should_panic(expected = "Deadline harus di masa depan")]
fn rejects_deadline_at_current_timestamp() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 100);
}

#[test]
#[should_panic(expected = "Deadline harus di masa depan")]
fn rejects_deadline_in_past() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 99);
}

#[test]
#[should_panic(expected = "ID tugas sudah dipakai")]
fn rejects_duplicate_id() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);
    add(&env, &contract_id, 1, 300);
}

#[test]
#[should_panic(expected = "Tugas sudah diselesaikan")]
fn rejects_second_completion() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&1);
    client.complete_task(&1);
}

#[test]
#[should_panic(expected = "Jadwal tidak ditemukan")]
fn get_missing_task_panics() {
    let (env, contract_id) = setup();

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.get_schedule(&99);
}

#[test]
fn task_stays_pending_after_deadline_until_completed() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);
    env.ledger().set_timestamp(201);

    let client = SchedulerContractClient::new(&env, &contract_id);
    assert_eq!(client.get_schedule(&1).status, symbol_short!("PENDING"));

    client.complete_task(&1);
    assert_eq!(client.get_schedule(&1).status, symbol_short!("EXPIRED"));
}

#[test]
fn done_status_remains_done_after_deadline() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 1, 200);
    env.ledger().set_timestamp(199);

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&1);
    assert_eq!(client.get_schedule(&1).status, symbol_short!("DONE"));

    env.ledger().set_timestamp(201);
    assert_eq!(client.get_schedule(&1).status, symbol_short!("DONE"));
}

// REG-01: a rejected duplicate creation must leave the original record untouched.
#[test]
fn duplicate_creation_preserves_original_task() {
    let (env, contract_id) = setup();
    let client = SchedulerContractClient::new(&env, &contract_id);
    let original_description = String::from_str(&env, "Original task");
    client.add_schedule(&1, &original_description, &200);

    let replacement_description = String::from_str(&env, "Replacement task");
    let duplicate_result =
        client.try_add_schedule(&1, &replacement_description, &300);
    assert!(duplicate_result.is_err());

    let stored = client.get_schedule(&1);
    assert_eq!(stored.id, 1);
    assert_eq!(stored.description, original_description);
    assert_eq!(stored.deadline, 200);
    assert_eq!(stored.status, symbol_short!("PENDING"));
}

// REG-02: an EXPIRED task is terminal and cannot be completed a second time.
#[test]
#[should_panic(expected = "Tugas sudah diselesaikan")]
fn expired_task_cannot_be_completed_twice() {
    let (env, contract_id) = setup();
    add(&env, &contract_id, 7, 200);
    env.ledger().set_timestamp(201);

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&7);
    assert_eq!(client.get_schedule(&7).status, symbol_short!("EXPIRED"));

    client.complete_task(&7);
}

// REG-03: distinct IDs must retain their own values in persistent storage.
#[test]
fn distinct_task_ids_coexist_without_overwrite() {
    let (env, contract_id) = setup();
    let client = SchedulerContractClient::new(&env, &contract_id);
    let first_description = String::from_str(&env, "First task");
    let second_description = String::from_str(&env, "Second task");

    client.add_schedule(&11, &first_description, &200);
    client.add_schedule(&22, &second_description, &300);

    let first = client.get_schedule(&11);
    let second = client.get_schedule(&22);

    assert_eq!(first.id, 11);
    assert_eq!(first.description, first_description);
    assert_eq!(first.deadline, 200);
    assert_eq!(first.status, symbol_short!("PENDING"));

    assert_eq!(second.id, 22);
    assert_eq!(second.description, second_description);
    assert_eq!(second.deadline, 300);
    assert_eq!(second.status, symbol_short!("PENDING"));
}

// REG-04: completion of a missing task must preserve the current failure behavior.
#[test]
#[should_panic(expected = "Tugas tidak ditemukan")]
fn completing_missing_task_panics() {
    let (env, contract_id) = setup();

    let client = SchedulerContractClient::new(&env, &contract_id);
    client.complete_task(&404);
}
