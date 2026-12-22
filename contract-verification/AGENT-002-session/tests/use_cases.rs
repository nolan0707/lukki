//! 场景用例：每条对应 `requirements.md` 的一个判定场景，用例名带场景编号。

mod common;

use agent002_session_contract::contract::*;
use common::*;

// ---------- F01 会话标识与运行实例、句柄分开且可跨恢复找回 ----------

#[test]
fn f01_s1_create_gives_id_handle_and_empty_projection() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    assert_eq!(created.handle.id(), created.id);
    let runtime = store.load_runtime(&created.id).expect("加载运行实例");
    assert_eq!(runtime.session_id(), created.id);
    let projection = runtime.projection().expect("读取投影");
    assert_eq!(projection.scope, ViewScope::ModelRequest);
    assert!(projection.items.is_empty());
}

#[test]
fn f01_s2_replace_runtime_keeps_id_old_handle_invalidated() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).expect("加载运行实例");
    let receipt = runtime
        .append_fact(NewFact::new(FactKind::Input, "第一条"))
        .expect("写入事实");
    created.handle.flush(receipt.write_id).unwrap();
    let before = runtime.projection().expect("读取投影");

    let replaced = store.load_runtime(&created.id).expect("替换运行实例");
    assert_eq!(replaced.session_id(), created.id);
    assert_eq!(created.handle.status(), HandleStatus::Invalidated);
    let after = replaced.projection().expect("读取投影");
    assert_eq!(before, after);
    assert_eq!(store.select(&created.id).expect("选择").id(), created.id);
}

#[test]
fn f01_s3_select_by_id_after_close() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let close = created.handle.close();
    let result = close
        .wait(std::time::Duration::from_secs(1))
        .expect("关闭完成");
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
    assert_eq!(created.handle.status(), HandleStatus::Closed);
    drop(created.handle);

    let handle = store.select(&created.id).expect("按标识再次选择");
    assert_eq!(handle.id(), created.id);
    assert_eq!(handle.status(), HandleStatus::Active);
}

#[test]
fn f01_s4_restore_unknown_id_not_found() {
    let (_storage, store) = durable_store();
    let unknown = SessionId::parse("从未创建的标识").unwrap();
    let result = store.restore(&unknown, RestoreRequest::history_only());
    assert_eq!(result.err(), Some(SessionError::NotFound));
    assert_eq!(store.select(&unknown).err(), Some(SessionError::NotFound));
}

// ---------- F02 输入与事实写入的完成点分别可观察 ----------

#[test]
fn f02_s1_submit_durable_three_completion_points() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let result = submit(&created.handle, "你好");
    assert_eq!(result.disposition(), Some(&Disposition::ExecuteNow));
    let write_id = result.write_id().expect("已接受");
    let pending = created.handle.completion(write_id).expect("读取完成点");
    assert_eq!(pending.in_session, PointState::Complete);
    assert_eq!(pending.store_accepted, PointState::Complete);
    assert_eq!(pending.flushed, PointState::Pending);
    let done = created.handle.flush(write_id).unwrap();
    assert_eq!(done.in_session, PointState::Complete);
    assert_eq!(done.store_accepted, PointState::Complete);
    assert_eq!(done.flushed, PointState::Complete);
}

#[test]
fn f02_s2_unflushed_not_in_durable_read() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let result = submit(&created.handle, "未刷写");
    let write_id = result.write_id().expect("已接受");
    let state = created.handle.completion(write_id).expect("读取完成点");
    assert_eq!(state.in_session, PointState::Complete);
    assert_eq!(state.store_accepted, PointState::Complete);
    assert_eq!(state.flushed, PointState::Pending);

    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
    assert!(storage.flushed_records(&created.id).is_empty());

    created.handle.flush(write_id).unwrap();
    let read = reader.read_facts().unwrap();
    assert_eq!(read.view.facts.len(), 1);
    assert_eq!(read.view.facts[0].content, "未刷写");
}

#[test]
fn f02_s3_flush_failure_reported() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let result = submit(&created.handle, "刷写失败");
    let write_id = result.write_id().expect("已接受");
    storage.fail_next_flush();
    let state = created.handle.flush(write_id).unwrap();
    assert_eq!(state.store_accepted, PointState::Complete);
    assert_eq!(state.flushed, PointState::Failed);
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
}

#[test]
fn f02_s4_append_failure_reported() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.fail_next_append();
    let result = submit(&created.handle, "存储拒绝");
    assert!(matches!(result.error(), Some(WriteError::WriteFailed(_))));
    let write_id = result.write_id().expect("写入编号仍可查");
    let state = created.handle.completion(write_id).expect("读取完成点");
    assert_eq!(state.store_accepted, PointState::Failed);
    assert_eq!(state.flushed, PointState::Pending);
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
}

#[test]
fn f02_s5_rejected_input_not_in_history() {
    let (storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable().with_acceptance(AcceptanceRule::RejectWhileBusy),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let result = submit(&created.handle, "被拒绝");
    assert_eq!(
        result.disposition(),
        Some(&Disposition::Rejected(RejectReason::SessionRule))
    );
    assert!(result.write_id().is_none());
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
    assert!(storage.flushed_records(&created.id).is_empty());
}

#[test]
fn f02_s6_wait_after_current_disposition() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable().with_acceptance(AcceptanceRule::WaitAfterCurrent),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let result = submit(&created.handle, "等前序结束");
    assert_eq!(result.disposition(), Some(&Disposition::WaitAfterCurrent));
}

#[test]
fn f02_s7_supplemental_input_visible_position() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let result = submit(&created.handle, "补充输入");
    assert_eq!(result.disposition(), Some(&Disposition::ExecuteNow));
    let write_id = result.write_id().expect("已接受");
    let position = created
        .handle
        .visible_position(write_id)
        .expect("读取生效位置");
    assert!(position.is_some());
}

#[test]
fn f02_s8_interrupt_retains_pending() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable()
            .with_acceptance(AcceptanceRule::WaitAfterCurrent)
            .with_interrupt(InterruptRule::RetainPending),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let result = submit(&created.handle, "待处理");
    let write_id = result.write_id().expect("已接受");
    let outcome = created.handle.interrupt().expect("中断");
    assert_eq!(
        outcome.unprocessed,
        vec![UnprocessedInput {
            write_id,
            disposition: UnprocessedDisposition::RetainedPending,
        }]
    );
    assert_eq!(created.handle.pending_inputs().unwrap().inputs.len(), 1);
}

#[test]
fn f02_s9_interrupt_discards_pending() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable()
            .with_acceptance(AcceptanceRule::WaitAfterCurrent)
            .with_interrupt(InterruptRule::Discard),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let write_id = submit(&created.handle, "待丢弃").write_id().unwrap();
    let outcome = created.handle.interrupt().expect("中断");
    assert_eq!(
        outcome.unprocessed,
        vec![UnprocessedInput {
            write_id,
            disposition: UnprocessedDisposition::Discarded,
        }]
    );
    assert!(created.handle.pending_inputs().unwrap().inputs.is_empty());
}

#[test]
fn f02_s10_interrupt_handles_separately() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable()
            .with_acceptance(AcceptanceRule::WaitAfterCurrent)
            .with_interrupt(InterruptRule::HandleSeparately),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    let write_id = submit(&created.handle, "另行处理").write_id().unwrap();
    let outcome = created.handle.interrupt().expect("中断");
    assert_eq!(
        outcome.unprocessed,
        vec![UnprocessedInput {
            write_id,
            disposition: UnprocessedDisposition::HandledSeparately,
        }]
    );
    assert!(created.handle.pending_inputs().unwrap().inputs.is_empty());
}

#[test]
fn f02_s11_memory_session_has_no_persistence_points() {
    let (_storage, store) = durable_store();
    let created = new_memory(&store);
    let result = submit(&created.handle, "内存会话");
    assert_eq!(result.disposition(), Some(&Disposition::ExecuteNow));
    let write_id = result.write_id().expect("已接受");
    let state = created.handle.completion(write_id).expect("读取完成点");
    assert_eq!(state.in_session, PointState::Complete);
    assert_eq!(state.store_accepted, PointState::NotApplicable);
    assert_eq!(state.flushed, PointState::NotApplicable);
}

// ---------- F03 事实记录与历史投影分开且投影变化不删除事实 ----------

fn facts_of(handle: &SessionHandle) -> Vec<FactRecord> {
    handle.facts().expect("读取事实").facts
}

#[test]
fn f03_s1_compress_keeps_facts_changes_projection() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "一");
    submit_flushed(&created.handle, "二");
    let runtime = store.load_runtime(&created.id).unwrap();
    let before = facts_of(&created.handle);

    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Compress {
                items: vec![ProjectionItem::new("压缩后的投影")],
                provenance: Provenance::Mapped(vec![ProjectionRef {
                    item_index: 0,
                    fact_position: 1,
                }]),
            },
        )
        .expect("应用压缩");
    let after = facts_of(&created.handle);
    assert_eq!(before, after);
    assert_eq!(
        store.reader(&created.id).read_facts().unwrap().view.facts,
        before
    );
    let projection = runtime.projection().expect("读取投影");
    assert_ne!(projection.items.len(), before.len());
    assert_eq!(projection.items.len(), 1);
}

#[test]
fn f03_s2_replace_keeps_facts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "原始");
    let runtime = store.load_runtime(&created.id).unwrap();
    let before = facts_of(&created.handle);
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Replace(vec![ProjectionItem::new("替换后的投影")]),
        )
        .expect("应用替换");
    assert_eq!(facts_of(&created.handle), before);
    assert_eq!(
        store.reader(&created.id).read_facts().unwrap().view.facts,
        before
    );
    let projection = runtime.projection().expect("读取投影");
    assert_eq!(projection.items, vec![ProjectionItem::new("替换后的投影")]);
}

#[test]
fn f03_s3_reset_keeps_facts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "重置前");
    let runtime = store.load_runtime(&created.id).unwrap();
    let before = facts_of(&created.handle);
    store
        .apply_projection_change(&created.id, ProjectionChange::Reset)
        .expect("应用重置");
    assert_eq!(facts_of(&created.handle), before);
    assert_eq!(
        store.reader(&created.id).read_facts().unwrap().view.facts,
        before
    );
    assert!(runtime.projection().expect("读取投影").items.is_empty());
}

#[test]
fn f03_s4_edit_keeps_facts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "编辑前");
    let runtime = store.load_runtime(&created.id).unwrap();
    let before = facts_of(&created.handle);
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Edit(vec![ProjectionItem::new("编辑后的投影")]),
        )
        .expect("应用编辑");
    assert_eq!(facts_of(&created.handle), before);
    assert_eq!(
        store.reader(&created.id).read_facts().unwrap().view.facts,
        before
    );
    let projection = runtime.projection().expect("读取投影");
    assert_eq!(projection.items, vec![ProjectionItem::new("编辑后的投影")]);
}

#[test]
fn f03_s5_rebuild_projection_keeps_facts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "甲");
    submit_flushed(&created.handle, "乙");
    let runtime = store.load_runtime(&created.id).unwrap();
    let before = facts_of(&created.handle);
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Rebuild {
                items: before
                    .iter()
                    .map(|f| ProjectionItem::new(&f.content))
                    .collect(),
                provenance: Provenance::Mapped(
                    before
                        .iter()
                        .enumerate()
                        .map(|(i, f)| ProjectionRef {
                            item_index: i,
                            fact_position: f.position,
                        })
                        .collect(),
                ),
            },
        )
        .expect("重建投影");
    let projection = runtime.projection().expect("读取投影");
    assert_eq!(projection.items.len(), before.len());
    assert_eq!(facts_of(&created.handle), before);
    assert_eq!(
        store.reader(&created.id).read_facts().unwrap().view.facts,
        before
    );
}

#[test]
fn f03_s6_three_views_scope_labels() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable().with_acceptance(AcceptanceRule::WaitAfterCurrent),
    );
    submit_flushed(&created.handle, "已有事实");
    let runtime = store.load_runtime(&created.id).unwrap();
    let _work = runtime.begin_work();
    submit(&created.handle, "待处理输入");

    assert_eq!(
        created.handle.facts().expect("读取事实").scope,
        ViewScope::FullFacts
    );
    let reader = store.reader(&created.id);
    let pending = reader.read_pending_inputs().unwrap();
    assert_eq!(pending.scope, ViewScope::PendingInputs);
    assert_eq!(pending.inputs.len(), 1);
    let projection = runtime.projection().expect("读取投影");
    assert_eq!(projection.scope, ViewScope::ModelRequest);
}

#[test]
fn f03_s7_app_reads_projection_provenance() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "事实一");
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Compress {
                items: vec![ProjectionItem::new("压缩后的投影")],
                provenance: Provenance::Mapped(vec![ProjectionRef {
                    item_index: 0,
                    fact_position: 1,
                }]),
            },
        )
        .expect("应用压缩");
    let view = created.handle.projection().expect("读取投影");
    match view.provenance {
        Provenance::Mapped(refs) => {
            assert!(!refs.is_empty());
            assert!(refs.iter().all(|r| r.fact_position >= 1));
        }
        Provenance::Unavailable => panic!("压缩后应保留对应关系"),
    }
}

#[test]
fn f03_s8_reader_reads_projection_provenance() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "事实一");
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Compress {
                items: vec![ProjectionItem::new("压缩后的投影")],
                provenance: Provenance::Mapped(vec![ProjectionRef {
                    item_index: 0,
                    fact_position: 1,
                }]),
            },
        )
        .expect("应用压缩");
    let view = store
        .reader(&created.id)
        .read_projection()
        .expect("读取投影");
    assert!(matches!(view.provenance, Provenance::Mapped(_)));
}

#[test]
fn f03_s9_app_sees_unavailable_provenance() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Replace(vec![ProjectionItem::new("无对应关系")]),
        )
        .expect("应用替换");
    let view = created.handle.projection().expect("读取投影");
    assert_eq!(view.provenance, Provenance::Unavailable);
}

#[test]
fn f03_s10_reader_sees_unavailable_provenance() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    store
        .apply_projection_change(
            &created.id,
            ProjectionChange::Replace(vec![ProjectionItem::new("无对应关系")]),
        )
        .expect("应用替换");
    let view = store
        .reader(&created.id)
        .read_projection()
        .expect("读取投影");
    assert_eq!(view.provenance, Provenance::Unavailable);
}

#[test]
fn f03_s11_transient_not_fact_until_completed() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable().with_acceptance(AcceptanceRule::WaitAfterCurrent),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let pending_write = submit(&created.handle, "待处理补充").write_id().unwrap();
    let draft = runtime.begin_response();
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());

    let response = draft.complete("完整响应").expect("完成响应");
    created.handle.flush(response.write_id).unwrap();
    work.finish(WorkTerminal::Completed).expect("报告终态");
    created.handle.flush(pending_write).unwrap();

    let read = reader.read_facts().unwrap();
    let contents: Vec<&str> = read.view.facts.iter().map(|f| f.content.as_str()).collect();
    assert!(contents.contains(&"完整响应"));
    assert!(contents.contains(&"待处理补充"));
}

// ---------- F04 持久化、损坏、版本与所有权异常可区分地观察与处置 ----------

fn stored(position: Position, tag: &str, content: &str) -> StoredRecord {
    StoredRecord {
        position,
        type_tag: tag.into(),
        content: content.into(),
    }
}

#[test]
fn f04_s1_write_failure_category() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.fail_next_append();
    let result = submit(&created.handle, "写失败");
    assert!(matches!(result.error(), Some(WriteError::WriteFailed(_))));
}

#[test]
fn f04_s2_partial_tail_prefix_readable() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: vec![stored(1, "input", "前缀事实")],
        anomalies: vec![StorageAnomaly::PartialTail { prefix_end: 1 }],
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert_eq!(read.prefix_end, Some(1));
    assert!(
        read.issues
            .contains(&ReadIssue::PartialTail { prefix_end: 1 })
    );
    assert_eq!(read.view.facts.len(), 1);
    assert_eq!(read.view.facts[0].content, "前缀事实");
}

#[test]
fn f04_s3_unknown_event_reported_facts_readable() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: vec![
            stored(1, "input", "之前"),
            stored(2, "未来事件类型", "未知内容"),
            stored(3, "input", "之后"),
        ],
        anomalies: Vec::new(),
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert!(
        read.issues
            .contains(&ReadIssue::UnknownEvent { position: 2 })
    );
    let positions: Vec<Position> = read.view.facts.iter().map(|f| f.position).collect();
    assert_eq!(positions, vec![1, 3]);
}

#[test]
fn f04_s4_version_incompatible_reported() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![StorageAnomaly::VersionIncompatible {
            supported: 1,
            found: 2,
        }],
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert!(read.issues.contains(&ReadIssue::VersionIncompatible {
        supported: 1,
        found: 2,
    }));
}

#[test]
fn f04_s5_corruption_and_missing_distinct() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![
            StorageAnomaly::SkippableCorruption { position: 2 },
            StorageAnomaly::MissingRecord { position: 3 },
        ],
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert!(
        read.issues
            .contains(&ReadIssue::SkippableCorruption { position: 2 })
    );
    assert!(
        read.issues
            .contains(&ReadIssue::MissingRecord { position: 3 })
    );
    assert_ne!(
        ReadIssue::SkippableCorruption { position: 2 },
        ReadIssue::MissingRecord { position: 3 }
    );
}

#[test]
fn f04_s6_in_place_repair_modifies_file() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let result = store
        .reader(&created.id)
        .repair(RepairMode::InPlace)
        .unwrap();
    assert!(result.modified_file);
}

#[test]
fn f04_s7_read_does_not_modify_file() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![StorageAnomaly::SkippableCorruption { position: 1 }],
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert!(!read.modified_file);
}

#[test]
fn f04_s8_copy_repair_does_not_modify_file() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let result = store
        .reader(&created.id)
        .repair(RepairMode::WriteCopy)
        .unwrap();
    assert!(!result.modified_file);
}

#[test]
fn f04_s9_gap_reported() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: vec![stored(1, "input", "一"), stored(3, "input", "三")],
        anomalies: vec![StorageAnomaly::Gap { position: 2 }],
    });
    let read = store.reader(&created.id).read_facts().unwrap();
    assert!(read.issues.contains(&ReadIssue::Gap { position: 2 }));
    let positions: Vec<Position> = read.view.facts.iter().map(|f| f.position).collect();
    assert_eq!(positions, vec![1, 3]);
}

#[test]
fn f04_s10_ownership_conflict_category() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "持有写者");

    let other = SessionStore::new_with_storage(storage.clone());
    let handle = other.select(&created.id).expect("另一写者选择会话");
    let result = submit(&handle, "另一写者");
    assert_eq!(result.error(), Some(&WriteError::OwnershipConflict));
    assert_ne!(
        result.error(),
        Some(&WriteError::WriteFailed("任何写失败".into()))
    );
}

#[test]
fn f04_s11_closed_handle_write_category() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .close()
        .wait(std::time::Duration::from_secs(1))
        .expect("关闭");
    let result = submit(&created.handle, "关闭后写入");
    assert_eq!(result.error(), Some(&WriteError::HandleClosed));
}

// ---------- F05 恢复范围区分且外部副作用未知结果不被假定未发生 ----------

#[test]
fn f05_s1_history_only_restore() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    append_flushed(&created.handle, &runtime, FactKind::Input, "输入");
    append_flushed(
        &created.handle,
        &runtime,
        FactKind::RequestSent,
        "请求已发出",
    );

    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复");
    assert_eq!(report.session_id, created.id);
    assert_eq!(report.history, ScopeOutcome::Completed);
    assert_eq!(report.config, ScopeOutcome::NotRequested);
    let handle = report.handle.expect("恢复得到新句柄");
    let facts = handle.facts().expect("读取事实");
    assert_eq!(facts.facts.len(), 2);
}

fn resume_after_fact(kind: FactKind) -> ResumeReport {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    append_flushed(&created.handle, &runtime, FactKind::Input, "输入");
    append_flushed(&created.handle, &runtime, kind, "最后提交");
    created.handle.resume_work().expect("续跑")
}

#[test]
fn f05_s2_resume_input_accepted() {
    let report = resume_after_fact(FactKind::Input);
    assert_eq!(report.last_committed_stage, Stage::InputAccepted);
}

#[test]
fn f05_s3_resume_request_prepared() {
    let report = resume_after_fact(FactKind::RequestPrepared);
    assert_eq!(report.last_committed_stage, Stage::RequestPrepared);
}

#[test]
fn f05_s4_resume_request_sent() {
    let report = resume_after_fact(FactKind::RequestSent);
    assert_eq!(report.last_committed_stage, Stage::RequestSent);
}

#[test]
fn f05_s5_resume_partial_response() {
    let report = resume_after_fact(FactKind::PartialResponse);
    assert_eq!(report.last_committed_stage, Stage::PartialResponse);
}

#[test]
fn f05_s6_resume_tool_result() {
    let report = resume_after_fact(FactKind::ToolResult);
    assert_eq!(report.last_committed_stage, Stage::ToolResult);
}

#[test]
fn f05_s7_resume_task_checkpoint() {
    let report = resume_after_fact(FactKind::TaskCheckpoint);
    assert_eq!(report.last_committed_stage, Stage::TaskCheckpoint);
}

#[test]
fn f05_s8_unknown_external_side_effect() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    append_flushed(&created.handle, &runtime, FactKind::Input, "输入");
    append_flushed(
        &created.handle,
        &runtime,
        FactKind::ExternalCall,
        "调用外部工具",
    );
    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复");
    assert_eq!(report.unknown_side_effects.len(), 1);
    assert_eq!(
        report.unknown_side_effects[0].outcome,
        SideEffectOutcome::Unknown
    );
    assert_eq!(report.unknown_side_effects[0].description, "调用外部工具");
    let handle = report.handle.unwrap();
    let resume = handle.resume_work().expect("续跑");
    assert_eq!(resume.unknown_side_effects.len(), 1);
    assert_eq!(
        resume.unknown_side_effects[0].outcome,
        SideEffectOutcome::Unknown
    );
}

#[test]
fn f05_s9_restore_reports_config_separately() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "事实");
    created
        .handle
        .update_config(ConfigUpdate {
            acceptance: Some(AcceptanceRule::RejectWhileBusy),
            interrupt: None,
        })
        .expect("修改配置");
    let report = store
        .restore(&created.id, RestoreRequest::history_and_config())
        .expect("恢复");
    assert_eq!(report.history, ScopeOutcome::Completed);
    assert_eq!(report.config, ScopeOutcome::Completed);
    let handle = report.handle.expect("恢复得到新句柄");
    assert_eq!(handle.facts().expect("读取事实").facts.len(), 1);
}

#[test]
fn f05_s10_history_missing() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![StorageAnomaly::MissingRecord { position: 1 }],
    });
    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复报告");
    assert_eq!(
        report.history,
        ScopeOutcome::Failed(RestoreFailure::HistoryMissing)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s11_history_corrupted() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![StorageAnomaly::SkippableCorruption { position: 1 }],
    });
    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复报告");
    assert_eq!(
        report.history,
        ScopeOutcome::Failed(RestoreFailure::HistoryCorrupted)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s12_history_version_incompatible() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_durable_read(DurableRead {
        records: Vec::new(),
        anomalies: vec![StorageAnomaly::VersionIncompatible {
            supported: 1,
            found: 9,
        }],
    });
    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复报告");
    assert_eq!(
        report.history,
        ScopeOutcome::Failed(RestoreFailure::HistoryVersionIncompatible)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s13_config_missing() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_config_read(ConfigRead::Missing);
    let report = store
        .restore(&created.id, RestoreRequest::history_and_config())
        .expect("恢复报告");
    assert_eq!(report.history, ScopeOutcome::Completed);
    assert_eq!(
        report.config,
        ScopeOutcome::Failed(RestoreFailure::ConfigMissing)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s14_config_corrupted() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_config_read(ConfigRead::Corrupted);
    let report = store
        .restore(&created.id, RestoreRequest::history_and_config())
        .expect("恢复报告");
    assert_eq!(
        report.config,
        ScopeOutcome::Failed(RestoreFailure::ConfigCorrupted)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s15_config_version_incompatible() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    storage.set_config_read(ConfigRead::VersionIncompatible);
    let report = store
        .restore(&created.id, RestoreRequest::history_and_config())
        .expect("恢复报告");
    assert_eq!(
        report.config,
        ScopeOutcome::Failed(RestoreFailure::ConfigVersionIncompatible)
    );
    assert!(report.handle.is_none());
}

#[test]
fn f05_s16_history_only_reports_config_not_requested() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "事实");
    created
        .handle
        .update_config(ConfigUpdate {
            acceptance: Some(AcceptanceRule::WaitAfterCurrent),
            interrupt: None,
        })
        .expect("修改配置");
    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("恢复");
    assert_eq!(report.history, ScopeOutcome::Completed);
    assert_eq!(report.config, ScopeOutcome::NotRequested);
    let handle = report.handle.expect("恢复得到句柄");
    assert_eq!(handle.facts().expect("读取历史").facts.len(), 1);
}

// ---------- F06 并发访问与重复请求的所有权冲突和去重作用域可观察 ----------

#[test]
fn f06_s1_other_writer_conflict_facts_unchanged() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "已有事实");
    let before = store.reader(&created.id).read_facts().unwrap().view.facts;

    let other = SessionStore::new_with_storage(storage.clone());
    let handle = other.select(&created.id).expect("并发访问方选择");
    let result = submit(&handle, "冲突写入");
    assert_eq!(result.error(), Some(&WriteError::OwnershipConflict));
    let after = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert_eq!(before, after);
}

#[test]
fn f06_s2_stale_app_write_conflicts() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "原有事实");
    let _ = created.handle.facts().expect("上次读取");

    let other = SessionStore::new_with_storage(storage.clone());
    let runtime = other.load_runtime(&created.id).expect("另一写者接管");
    let receipt = runtime
        .append_fact(NewFact::new(FactKind::Input, "对方追加"))
        .expect("对方写入");
    other
        .select(&created.id)
        .unwrap()
        .flush(receipt.write_id)
        .unwrap();

    let result = submit(&created.handle, "旧快照写入");
    assert_eq!(result.error(), Some(&WriteError::OwnershipConflict));
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert!(facts.iter().any(|f| f.content == "对方追加"));
}

#[test]
fn f06_s3_two_writers_sequential_same_order() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "第一");

    let other = SessionStore::new_with_storage(storage.clone());
    let runtime = other.load_runtime(&created.id).expect("另一写者接管");
    let handle = other.select(&created.id).expect("另一写者句柄");
    append_flushed(&handle, &runtime, FactKind::Input, "第二");

    let reader_facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    let other_facts = handle.facts().expect("读取事实").facts;
    let contents: Vec<&str> = reader_facts.iter().map(|f| f.content.as_str()).collect();
    assert_eq!(contents, vec!["第一", "第二"]);
    assert_eq!(reader_facts, other_facts);
}

#[test]
fn f06_s4_duplicate_request_replays_first_result() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let first = created
        .handle
        .submit(Input::text("请求"), request("req-1", RequestKind::Input));
    let first_id = first.write_id().expect("首次接受");
    created.handle.flush(first_id).unwrap();
    let second = created
        .handle
        .submit(Input::text("请求"), request("req-1", RequestKind::Input));
    assert!(second.is_replayed());
    assert_eq!(second.write_id(), Some(first_id));
    assert_eq!(second.disposition(), first.disposition());
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert_eq!(facts.len(), 1);
}

#[test]
fn f06_s5_concurrent_party_other_session_same_request_conflicts() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .submit(Input::text("原请求"), request("shared", RequestKind::Input));

    let other = SessionStore::new_with_storage(storage.clone());
    let other_session = other.create(SessionConfig::durable()).expect("另一会话");
    let result = other_session.handle.submit(
        Input::text("另一请求"),
        request("shared", RequestKind::Input),
    );
    assert_eq!(result.error(), Some(&WriteError::RequestConflict));
    assert!(
        store
            .reader(&other_session.id)
            .read_facts()
            .unwrap()
            .view
            .facts
            .is_empty()
    );
}

#[test]
fn f06_s6_same_session_other_type_conflicts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .submit(Input::text("请求"), request("req-2", RequestKind::Input));
    let result = created
        .handle
        .submit(Input::text("控制"), request("req-2", RequestKind::Control));
    assert_eq!(result.error(), Some(&WriteError::RequestConflict));
}

#[test]
fn f06_s7_dedup_scope_by_session_and_kind() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .submit(Input::text("请求"), request("req-3", RequestKind::Input));
    let scope = created
        .handle
        .dedup_scope(&RequestId::new("req-3"))
        .expect("去重作用域");
    assert_eq!(
        scope,
        DedupScope {
            session: created.id,
            kind: RequestKind::Input,
        }
    );
}

#[test]
fn f06_s8_concurrent_party_duplicate_replays() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let first = created
        .handle
        .submit(Input::text("请求"), request("req-4", RequestKind::Input));
    let first_id = first.write_id().expect("首次接受");
    created.handle.flush(first_id).unwrap();

    let other = SessionStore::new_with_storage(storage.clone());
    let handle = other.select(&created.id).expect("并发访问方选择");
    let second = handle.submit(Input::text("请求"), request("req-4", RequestKind::Input));
    assert!(second.is_replayed());
    assert_eq!(second.write_id(), Some(first_id));
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert_eq!(facts.len(), 1);
}

#[test]
fn f06_s9_app_other_session_same_request_conflicts() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created.handle.submit(
        Input::text("原请求"),
        request("shared-2", RequestKind::Input),
    );
    let another = new_durable(&store);
    let result = another.handle.submit(
        Input::text("另一会话请求"),
        request("shared-2", RequestKind::Input),
    );
    assert_eq!(result.error(), Some(&WriteError::RequestConflict));
}

#[test]
fn f06_s10_concurrent_party_other_type_conflicts() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .submit(Input::text("请求"), request("req-5", RequestKind::Input));

    let other = SessionStore::new_with_storage(storage.clone());
    let handle = other.select(&created.id).expect("并发访问方选择");
    let result = handle.submit(Input::text("控制"), request("req-5", RequestKind::Control));
    assert_eq!(result.error(), Some(&WriteError::RequestConflict));
}

// ---------- F07 分支得到独立身份、精确继承前缀、来源记录与继承范围报告 ----------

fn branch_fixture() -> (
    std::sync::Arc<agent002_session_contract::stubs::StubStorage>,
    SessionStore,
    CreatedSession,
    Vec<Position>,
) {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let p1 = append_flushed_pos(&created.handle, "一");
    let p2 = append_flushed_pos(&created.handle, "二");
    let p3 = append_flushed_pos(&created.handle, "三");
    (storage, store, created, vec![p1, p2, p3])
}

fn append_flushed_pos(handle: &SessionHandle, text: &str) -> Position {
    let result = submit(handle, text);
    let write_id = result.write_id().expect("已接受");
    handle.flush(write_id).unwrap();
    handle
        .visible_position(write_id)
        .expect("生效位置")
        .expect("已生效")
}

#[test]
fn f07_s1_branch_inherits_prefix_only() {
    let (_storage, _store, created, positions) = branch_fixture();
    let branch = created.handle.branch(positions[1]).expect("分支");
    assert_ne!(branch.id, created.id);
    let branch_facts = branch.handle.facts().expect("读取分支事实");
    let contents: Vec<&str> = branch_facts
        .facts
        .iter()
        .map(|f| f.content.as_str())
        .collect();
    assert_eq!(contents, vec!["一", "二"]);
    let original_facts = created.handle.facts().expect("读取原会话事实");
    assert_eq!(original_facts.facts.len(), 3);
}

#[test]
fn f07_s2_branch_and_original_isolated() {
    let (_storage, store, created, positions) = branch_fixture();
    let branch = created.handle.branch(positions[1]).expect("分支");
    submit_flushed(&created.handle, "原会话追加");
    submit_flushed(&branch.handle, "分支追加");

    let original = store.reader(&created.id).read_facts().unwrap().view.facts;
    let branched = store.reader(&branch.id).read_facts().unwrap().view.facts;
    let original_contents: Vec<&str> = original.iter().map(|f| f.content.as_str()).collect();
    let branch_contents: Vec<&str> = branched.iter().map(|f| f.content.as_str()).collect();
    assert!(original_contents.contains(&"原会话追加"));
    assert!(!original_contents.contains(&"分支追加"));
    assert!(branch_contents.contains(&"分支追加"));
    assert!(!branch_contents.contains(&"原会话追加"));
}

#[test]
fn f07_s3_reader_sees_branch_source() {
    let (_storage, store, created, positions) = branch_fixture();
    let branch = created.handle.branch(positions[1]).expect("分支");
    let source = store.reader(&branch.id).branch_source().unwrap();
    assert_eq!(
        source,
        Some(BranchSource {
            session: created.id.clone(),
            cut: positions[1],
        })
    );
}

#[test]
fn f07_s4_branch_result_has_source() {
    let (_storage, _store, created, positions) = branch_fixture();
    let branch = created.handle.branch(positions[1]).expect("分支");
    assert_eq!(
        branch.source,
        BranchSource {
            session: created.id.clone(),
            cut: positions[1],
        }
    );
}

#[test]
fn f07_s5_inheritance_report_lists_three_categories() {
    let (_storage, _store, created, positions) = branch_fixture();
    submit_flushed(&created.handle, "更多");
    let branch = created.handle.branch(positions[1]).expect("分支");
    for category in [
        StateCategory::Config,
        StateCategory::Projection,
        StateCategory::PendingInputs,
    ] {
        let value = branch.inheritance.get(category);
        assert!(matches!(
            value,
            InheritanceValue::Inherited | InheritanceValue::Reset | InheritanceValue::Undefined
        ));
    }
}

#[test]
fn f07_s6_unlisted_state_reported_undefined() {
    let (_storage, _store, created, positions) = branch_fixture();
    let branch = created.handle.branch(positions[1]).expect("分支");
    assert_eq!(
        branch
            .inheritance
            .get(StateCategory::Other("自定义状态".into())),
        InheritanceValue::Undefined
    );
    assert_eq!(branch.inheritance.unlisted(), InheritanceValue::Undefined);
}

// ---------- F08 回退暴露冲突并保留历史 ----------

#[test]
fn f08_s1_revert_moves_pointer_keeps_history() {
    let (_storage, store, created, positions) = branch_fixture();
    let result = created.handle.revert(positions[1]).unwrap();
    assert_eq!(
        result,
        RevertResult::Reverted {
            pointer: positions[1]
        }
    );
    assert_eq!(
        created.handle.current_pointer().expect("当前指向"),
        positions[1]
    );
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert_eq!(facts.len(), 3);
    assert!(facts.iter().any(|f| f.content == "三"));
}

#[test]
fn f08_s2_revert_conflict_does_not_apply() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let p1 = append_flushed_pos(&created.handle, "一");
    let p2 = append_flushed_pos(&created.handle, "二");
    let before_pointer = created.handle.current_pointer().expect("回退前指向");
    assert_eq!(before_pointer, p2);

    let other = SessionStore::new_with_storage(storage.clone());
    let runtime = other.load_runtime(&created.id).expect("另一写者接管");
    let handle = other.select(&created.id).unwrap();
    append_flushed(&handle, &runtime, FactKind::Input, "对方追加");

    let result = created.handle.revert(p1).unwrap();
    match result {
        RevertResult::Conflict { .. } => {}
        other => panic!("应得到冲突，实际 {other:?}"),
    }
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert!(facts.iter().any(|f| f.content == "对方追加"));
    assert_eq!(
        store
            .reader(&created.id)
            .current_pointer()
            .expect("当前指向"),
        created.handle.current_pointer().expect("当前指向")
    );
}

#[test]
fn f08_s3_revert_result_and_reader_view() {
    let (_storage, store, created, positions) = branch_fixture();
    let before = store.reader(&created.id).read_facts().unwrap().view.facts;
    let result = created.handle.revert(positions[0]).unwrap();
    assert_eq!(
        result,
        RevertResult::Reverted {
            pointer: positions[0]
        }
    );
    let reader = store.reader(&created.id);
    assert_eq!(reader.read_facts().unwrap().view.facts, before);
    assert_eq!(reader.current_pointer().expect("当前指向"), positions[0]);
}

// ---------- F09 关闭有明确完成点且关闭后旧句柄失效 ----------

#[test]
fn f09_s1_close_flushes_pending_facts() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "已提交");
    let pending = submit(&created.handle, "待处理写入").write_id().unwrap();
    let result = created
        .handle
        .close()
        .wait(std::time::Duration::from_secs(1))
        .expect("关闭");
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
    let flushed = storage.flushed_records(&created.id);
    let contents: Vec<&str> = flushed.iter().map(|r| r.content.as_str()).collect();
    assert!(contents.contains(&"已提交"));
    assert!(contents.contains(&"待处理写入"));
    assert_eq!(
        created.handle.completion(pending).unwrap().flushed,
        PointState::Complete
    );
}

#[test]
fn f09_s2_close_rejects_new_input_reports_in_flight() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let close = created.handle.close();
    let late = submit(&created.handle, "关闭开始后的输入");
    assert_eq!(
        late.disposition(),
        Some(&Disposition::Rejected(RejectReason::Closing))
    );
    work.finish(WorkTerminal::Completed).expect("工作完成");
    let result = close.wait(std::time::Duration::from_secs(1)).expect("关闭");
    assert_eq!(result.in_flight, vec![WorkTerminal::Completed]);
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
}

#[test]
fn f09_s3_close_reports_cancelled_work() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let close = created.handle.close();
    work.finish(WorkTerminal::Cancelled).expect("取消");
    let result = close.wait(std::time::Duration::from_secs(1)).expect("关闭");
    assert_eq!(result.in_flight, vec![WorkTerminal::Cancelled]);
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
}

#[test]
fn f09_s4_close_reports_failed_work() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let close = created.handle.close();
    work.finish(WorkTerminal::Failed {
        reason: "模型错误".into(),
    })
    .expect("失败终态");
    let result = close.wait(std::time::Duration::from_secs(1)).expect("关闭");
    assert_eq!(
        result.in_flight,
        vec![WorkTerminal::Failed {
            reason: "模型错误".into()
        }]
    );
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
}

#[test]
fn f09_s5_close_reports_flush_failure() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let write_id = submit(&created.handle, "待持久化").write_id().unwrap();
    storage.fail_next_flush();
    let result = created
        .handle
        .close()
        .wait(std::time::Duration::from_secs(1))
        .expect("关闭");
    assert!(matches!(result.outcome, CloseOutcome::Failed { .. }));
    let state = created.handle.completion(write_id).expect("完成点");
    assert_eq!(state.flushed, PointState::Failed);
    assert!(storage.flushed_records(&created.id).is_empty());
}

#[test]
fn f09_s6_closed_handle_write_rejected_no_new_fact() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "已有事实");
    created
        .handle
        .close()
        .wait(std::time::Duration::from_secs(1))
        .expect("关闭");
    let result = submit(&created.handle, "关闭后写入");
    assert_eq!(result.error(), Some(&WriteError::HandleClosed));
    let facts = store.reader(&created.id).read_facts().unwrap().view.facts;
    assert_eq!(facts.len(), 1);
}

#[test]
fn f09_s7_late_write_after_close_not_accepted() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let close = created.handle.close();
    close.wait(std::time::Duration::from_secs(1)).expect("关闭");
    let result = submit(&created.handle, "迟到写入");
    assert_eq!(result.error(), Some(&WriteError::HandleClosed));
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
}
