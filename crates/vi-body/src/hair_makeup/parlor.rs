//! A shop may suspend a preview. Only a recognized parlor can change saved ink.
//! The script thread owns the visit. Existing clothing callbacks only record
//! request evidence while a visit is active. They never read outfits or write files.
use super::*;
use std::sync::atomic::AtomicBool;

type Ink = HashMap<u32, (u32, u32)>;
type Player = (usize, u32, CharacterSlot);

#[derive(Debug, PartialEq, Eq)]
struct Look {
    head: u32,
    ink: Ink,
}

fn player_look(ped: usize) -> Option<Look> {
    let worn = wardrobe_naked::complete_worn_pieces(ped);
    let head = worn.iter().find(|p| p.slot == body_details::SLOT_HEADS)?.item;
    let (items, slots) = known_tattoo_items_and_slots();
    let mut ink = Ink::new();
    for p in worn {
        if !PIERCING_SLOTS.contains(&p.slot)
            && is_tattoo_worn_piece_with(p.item, p.variant, p.slot, &items, &slots, item_has_tattoo_tag)
        {
            // An old and a new item in the same slot can coexist during streaming.
            if p.slot != 0 && ink.values().any(|&(_, sl)| sl == p.slot) {
                return None;
            }
            ink.insert(p.item, (resolve_persist_variant(p.item, p.variant), p.slot));
        }
    }
    Some(Look { head, ink })
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Changes {
    added: Ink,
    removed: HashSet<u32>,
}

impl Changes {
    fn apply(&self, mods: &mut PersistentBodyMods) -> bool {
        let before = mods.clone();
        for &item in &self.removed {
            mods.tattoos.remove(&item);
            mods.removed_tattoos.insert(item);
        }
        for (&item, &(variant, slot)) in &self.added {
            mods.removed_tattoos.remove(&item);
            insert_tattoo_exclusive(&mut mods.tattoos, item, variant, slot);
        }
        *mods != before
    }

    fn clear_stale_edits(&self, sync: &mut PostWardrobePlayerSync) {
        sync.added_items.retain(|item, &mut (_, slot)| {
            !self.removed.contains(item)
                && !self.added.contains_key(item)
                && !(slot != 0 && self.added.values().any(|&(_, sl)| sl == slot))
        });
        sync.removed_items.retain(|item| !self.added.contains_key(item));
    }

    fn commit(self, slot: CharacterSlot) {
        let idx = slot_idx(slot);
        if let Ok(mut pending) = POST_WARDROBE_PLAYER_SYNC.lock() {
            if let Some(sync) = pending.as_mut().filter(|s| s.slot == slot) {
                self.clear_stale_edits(sync);
            }
        }
        if let Ok(mut runtime) = PERSISTENT_BODY_MODS.lock() {
            self.apply(&mut runtime[idx]);
        }
        let changed = DISK_BODY_MODS.lock().is_ok_and(|mut disk| self.apply(&mut disk[idx]));
        if changed {
            save_disk_body_mods();
        }
        tracing::info!(
            "vi_body [parlor]: settled {slot:?} added={} removed={} disk_state_changed={changed}",
            self.added.len(),
            self.removed.len()
        );
    }
}

struct Visit {
    player: Player,
    before: Look,
    request: Option<(u32, HashSet<u32>)>,
    removals: HashSet<u32>,
    applied: Option<u64>,
    closed: Option<u64>,
    candidate: Option<(u64, Look)>,
}

impl Visit {
    fn attach(&mut self, ped: usize, id: u32) {
        if ped != self.player.0 || id as u16 == u16::MAX {
            return;
        }
        // A delayed apply may finish an in-shop request. A new outfit request
        // after the shop closes invalidates the sample, even for the same player.
        if self.closed.is_some() {
            self.invalidate();
            return;
        }
        self.request = Some((id, HashSet::new()));
    }

    fn invalidate(&mut self) {
        self.request = None;
        self.applied = None;
        self.candidate = None;
        self.removals.clear();
    }

    fn remove(&mut self, id: u32, item: u32) {
        if let Some((req, items)) = &mut self.request {
            if id == *req && self.before.ink.contains_key(&item) {
                items.insert(item);
            }
        }
    }

    fn applied(&mut self, ped: usize, id: u32, now: u64) {
        if ped != self.player.0 || id as u16 == u16::MAX {
            return;
        }
        // Only an accepted native request on the actual player can authorize
        // a removal. Never infer deletion from an absent tattoo in a snapshot.
        let Some((_, removed)) = self.request.take().filter(|(req, _)| *req == id) else {
            self.invalidate();
            return;
        };
        // A later accepted outfit supersedes a previous preview removal.
        self.removals = removed;
        self.applied = Some(now);
        self.candidate = None;
    }

    fn changes(&mut self, now: u64, look: Option<Look>) -> Option<Changes> {
        let Some(look) = look.filter(|v| v.head == self.before.head && *v != self.before) else {
            self.candidate = None;
            return None;
        };
        let after = match &self.candidate {
            Some((since, previous)) if *previous == look => {
                if now.saturating_sub(*since) < 300 {
                    return None;
                }
                &previous.ink
            }
            _ => {
                self.candidate = Some((now, look));
                return None;
            }
        };
        let mut delta = Changes::default();
        for (&item, &pair) in after {
            if self.before.ink.get(&item) != Some(&pair) {
                delta.added.insert(item, pair);
            }
        }
        for &item in &self.removals {
            if !after.contains_key(&item) {
                delta.removed.insert(item);
            }
        }
        (!delta.added.is_empty() || !delta.removed.is_empty()).then_some(delta)
    }
}

#[derive(Default)]
struct Tracker {
    visit: Option<Visit>,
    blocked: bool,
}

#[derive(Default, Clone, Copy)]
struct Frame {
    now: u64,
    player: Option<Player>,
    parlor: bool,
    fresh_query: bool,
    menu: bool,
    recent_ui: bool,
    other: bool,
    wardrobe: bool,
    confirmed_wardrobe: bool,
    settling: bool,
}

impl Tracker {
    fn step(&mut self, f: Frame, read: impl FnOnce(usize) -> Option<Look>) -> (bool, Option<Changes>) {
        let open = f.menu || f.parlor || f.other;
        let pause = open || f.recent_ui;
        if f.wardrobe
            || f.other
            || f.player.is_none()
            || self.visit.as_ref().is_some_and(|v| Some(v.player) != f.player)
        {
            self.visit = None;
            self.blocked = open;
            return (
                if f.wardrobe {
                    !f.confirmed_wardrobe || f.other || f.parlor
                } else {
                    pause
                },
                None,
            );
        }
        if self.blocked {
            self.blocked = open;
            return (pause, None);
        }
        if open {
            if self.visit.as_ref().is_some_and(|v| v.closed.is_some()) {
                // A new menu interrupts the old visit. Do not attribute it to
                // the previous catalog, even if the two visits share a player.
                self.visit = None;
                self.blocked = true;
            } else if self.visit.is_none() && f.menu && f.fresh_query {
                if let Some(player) = f.player {
                    if let Some(before) = read(player.0) {
                        tracing::info!("vi_body [parlor]: tracking {:?} tattoos={}", player.2, before.ink.len());
                        self.visit = Some(Visit {
                            player,
                            before,
                            request: None,
                            removals: HashSet::new(),
                            applied: None,
                            closed: None,
                            candidate: None,
                        });
                    }
                }
            }
            return (true, None);
        }
        let Some(v) = &mut self.visit else {
            return (pause, None);
        };
        let elapsed = f.now.saturating_sub(*v.closed.get_or_insert(f.now));
        if elapsed > 4000 {
            tracing::info!(
                "vi_body [parlor]: no confirmed change, player_apply={}",
                v.applied.is_some()
            );
            self.visit = None;
            return (pause, None);
        }
        if f.recent_ui || f.settling || elapsed < 450 || v.applied.is_none_or(|at| f.now.saturating_sub(at) < 450) {
            v.candidate = None;
            return (true, None);
        }
        let delta = v.changes(f.now, read(v.player.0));
        if delta.is_some() {
            self.visit = None;
        }
        (true, delta)
    }
}

static TRACKER: Mutex<Tracker> = Mutex::new(Tracker {
    visit: None,
    blocked: false,
});
static ACTIVE: AtomicBool = AtomicBool::new(false);
static RELOADING: AtomicBool = AtomicBool::new(false);

fn record(note: impl FnOnce(&mut Visit)) {
    if ACTIVE.load(Ordering::Acquire) {
        if let Ok(mut tracker) = TRACKER.try_lock() {
            if let Some(visit) = &mut tracker.visit {
                note(visit);
            }
        }
    }
}

pub(crate) fn attached(ped: usize, id: u32) {
    record(|v| v.attach(ped, id));
}
pub(crate) fn removed(id: u32, item: u32) {
    record(|v| v.remove(id, item));
}
pub(crate) fn applied(ped: usize, id: u32, now: u64) {
    record(|v| v.applied(ped, id, now));
}
pub(crate) fn on_reload() {
    RELOADING.store(true, Ordering::Release);
}

pub(crate) fn tick(
    now: u64,
    player: Option<Player>,
    catalog: u32,
    menu: bool,
    wardrobe: bool,
    salon: bool,
    settling: bool,
) -> bool {
    let parlor = is_tattoo_parlor_catalog(catalog);
    let reloading = RELOADING.swap(false, Ordering::AcqRel);
    let player = player.filter(|_| state::is_enabled() && !reloading);
    let frame = Frame {
        now,
        player,
        parlor,
        menu,
        wardrobe,
        settling,
        fresh_query: menu && wardrobe_studio::take_parlor_query(now),
        other: salon || (catalog != 0 && !parlor),
        recent_ui: crate::accessory_guard::is_shop_ui_active(now),
        confirmed_wardrobe: wardrobe && wardrobe_studio::wardrobe_catalog_selected(),
    };
    let (pause, delta) = {
        let mut tracker = TRACKER.lock().unwrap_or_else(|e| e.into_inner());
        let result = tracker.step(frame, player_look);
        ACTIVE.store(tracker.visit.is_some(), Ordering::Release);
        result
    };
    if let (Some(delta), Some((ped, handle, slot))) = (delta, player) {
        if !RELOADING.load(Ordering::Acquire)
            && rva::local_player_ped() == Some(ped)
            && rva::is_ped_handle_live(ped, handle)
            && rva::identify_ped(ped) == Some(slot)
        {
            delta.commit(slot);
        }
    }
    pause
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Player = (11, 101, CharacterSlot::Mandy);
    const OLD: u32 = 0x10101010;
    const NEW: u32 = 0x20202020;
    const ARM: u32 = 0x30303030;

    fn look(items: &[u32]) -> Look {
        Look {
            head: 7,
            ink: items.iter().map(|&i| (i, (BASE_VARIANT, ARM))).collect(),
        }
    }

    fn idle(now: u64) -> Frame {
        Frame {
            now,
            player: Some(A),
            ..Frame::default()
        }
    }

    fn open() -> Tracker {
        let mut t = Tracker::default();
        let f = Frame {
            menu: true,
            parlor: true,
            fresh_query: true,
            ..idle(100)
        };
        assert_eq!(t.step(f, |_| Some(look(&[OLD]))), (true, None));
        assert!(t.visit.is_some());
        t
    }

    fn apply(t: &mut Tracker, removal: Option<u32>) {
        let v = t.visit.as_mut().unwrap();
        v.attach(A.0, 22);
        if let Some(item) = removal {
            v.remove(22, item);
        }
        v.applied(A.0, 22, 200);
    }

    fn close(t: &mut Tracker, now: u64, items: &[u32]) -> Option<Changes> {
        t.step(idle(now), |_| Some(look(items))).1
    }

    #[test]
    fn unknown_shop_and_quiet_menu_only_suspend_composition() {
        for mode in 0..3 {
            let mut t = Tracker::default();
            for now in [100, 1600, 1750, 30100] {
                let frame = Frame {
                    menu: true,
                    other: mode == 0,
                    parlor: mode == 1,
                    ..idle(now)
                };
                assert_eq!(t.step(frame, |_| panic!("no parlor entry")), (true, None));
            }
            assert_eq!(
                t.step(
                    Frame {
                        recent_ui: true,
                        ..idle(30250)
                    },
                    |_| unreachable!()
                ),
                (true, None)
            );
            assert_eq!(t.step(idle(32000), |_| unreachable!()), (false, None));
        }
    }

    #[test]
    fn confirmed_wardrobe_keeps_preview_but_stale_wardrobe_is_blocked() {
        let mut t = Tracker::default();
        for confirmed in [false, true] {
            let frame = Frame {
                menu: true,
                wardrobe: true,
                recent_ui: true,
                confirmed_wardrobe: confirmed,
                ..idle(400)
            };
            assert_eq!(t.step(frame, |_| unreachable!()), (!confirmed, None));
        }
        assert_eq!(t.step(idle(2500), |_| unreachable!()), (false, None));
    }

    #[test]
    fn catalog_gap_and_ui_expiry_produce_only_one_settled_change() {
        let mut t = open();
        apply(&mut t, Some(OLD));
        for now in [300, 2500, 5500] {
            assert_eq!(
                t.step(
                    Frame {
                        menu: true,
                        ..idle(now)
                    },
                    |_| unreachable!()
                ),
                (true, None)
            );
        }
        for now in [5650, 6000, 6950] {
            assert_eq!(
                t.step(
                    Frame {
                        recent_ui: true,
                        ..idle(now)
                    },
                    |_| unreachable!()
                ),
                (true, None)
            );
        }
        assert!(close(&mut t, 7200, &[NEW]).is_none());
        assert!(close(&mut t, 7350, &[NEW]).is_none());
        let change = close(&mut t, 7500, &[NEW]).unwrap();
        assert_eq!(change.added, look(&[NEW]).ink);
        assert_eq!(change.removed, HashSet::from([OLD]));
        assert_eq!(t.step(idle(7650), |_| unreachable!()), (false, None));
        assert!(close(&mut t, 9300, &[]).is_none());
    }

    #[test]
    fn cancel_or_failed_or_preview_apply_never_adopts_a_candidate() {
        for kind in 0..5 {
            let mut t = open();
            let v = t.visit.as_mut().unwrap();
            v.attach(A.0, 12);
            v.remove(12, OLD);
            match kind {
                0 => {}
                1 => v.applied(99, 12, 200),
                2 => v.applied(A.0, 13, 200),
                3 => v.applied(A.0, 12, 200),
                _ => {
                    v.attach(A.0, 0xffff);
                    v.applied(A.0, 0xffff, 200);
                }
            }
            for now in [300, 900, 1200, 3300, 4500] {
                assert!(close(&mut t, now, if kind == 3 { &[OLD] } else { &[NEW] }).is_none());
            }
            assert!(t.visit.is_none());
        }
    }

    #[test]
    fn missing_tattoo_without_matching_removal_preserves_saved_ink() {
        for req in [None, Some(21), Some(23)] {
            let mut t = open();
            let v = t.visit.as_mut().unwrap();
            v.attach(A.0, 22);
            if let Some(req) = req {
                v.remove(req, OLD);
            }
            v.applied(A.0, 22, 200);
            for now in [300, 900, 1200, 3000, 4500] {
                assert!(close(&mut t, now, &[]).is_none());
            }
        }
    }

    #[test]
    fn explicit_last_tattoo_removal_survives_reload_without_clobbering_other_slots() {
        let mut t = open();
        apply(&mut t, Some(OLD));
        assert!(close(&mut t, 300, &[]).is_none());
        assert!(close(&mut t, 900, &[]).is_none());
        let delta = close(&mut t, 1200, &[]).unwrap();
        let mut db: [PersistentBodyMods; 4] = std::array::from_fn(|_| Default::default());
        let slot = slot_idx(A.2);
        let d = &mut db[slot];
        d.tattoos = look(&[OLD]).ink;
        d.grooming.insert(SLOT_HAIR, (71, BASE_VARIANT));
        d.piercings.insert(SLOT_PIERCING_NOSE, (72, BASE_VARIANT));
        d.removed_tattoos.insert(73);
        assert!(delta.apply(d));
        assert!(!delta.apply(d));
        let json = serialize_disk_mods(&db);
        let restored = deserialize_disk_mods(&json);
        assert_eq!(db, restored);
        let mut face = BTreeMap::new();
        face.insert(format!("{ARM:#010x}"), format!("{OLD:#010x}:{BASE_VARIANT:#010x}"));
        let m = merge_persisted_body_mods(&face, &restored[slot]);
        assert!(m.tattoos.is_empty());
        assert!(m.removed_tattoos.contains(&OLD) && m.removed_tattoos.contains(&73));
        assert_eq!(m.grooming[&SLOT_HAIR].0, 71);
        assert_eq!(m.piercings[&SLOT_PIERCING_NOSE].0, 72);
    }

    #[test]
    fn before_after_delta_keeps_unrelated_ink_and_retires_conflicting_queued_work() {
        let mut t = open();
        apply(&mut t, None);
        assert!(close(&mut t, 300, &[NEW]).is_none());
        assert!(close(&mut t, 900, &[NEW]).is_none());
        let delta = close(&mut t, 1200, &[NEW]).unwrap();
        let mut d = PersistentBodyMods::default();
        d.tattoos.insert(OLD, (BASE_VARIANT, ARM));
        d.tattoos.insert(41, (BASE_VARIANT, 99));
        d.removed_tattoos.insert(NEW);
        let mut queue = PostWardrobePlayerSync {
            slot: A.2,
            pieces: HashMap::new(),
            piercings: HashMap::new(),
            dirty_edits: HashMap::new(),
            removed_items: d.removed_tattoos.clone(),
            added_items: d.tattoos.clone(),
            run_after_ms: 500,
            expires_ms: 25000,
            retries_left: 4,
        };
        delta.clear_stale_edits(&mut queue);
        assert!(queue.removed_items.is_empty());
        assert_eq!(queue.added_items.keys().copied().collect::<Vec<_>>(), vec![41]);
        assert!(delta.apply(&mut d));
        assert!(!d.removed_tattoos.contains(&NEW));
        assert!(!d.tattoos.contains_key(&OLD));
        assert!(d.tattoos.contains_key(&NEW) && d.tattoos.contains_key(&41));
    }

    #[test]
    fn player_swap_reload_and_other_menus_abandon_pending_transactions() {
        for f in [
            Frame {
                player: None,
                ..idle(960)
            },
            Frame {
                player: Some((22, A.1, A.2)),
                ..idle(960)
            },
            Frame {
                player: Some((A.0, 111, A.2)),
                ..idle(960)
            },
            Frame {
                player: Some((A.0, A.1, CharacterSlot::Lucia)),
                ..idle(960)
            },
            Frame {
                wardrobe: true,
                confirmed_wardrobe: true,
                ..idle(960)
            },
            Frame {
                other: true,
                ..idle(960)
            },
            Frame {
                menu: true,
                ..idle(960)
            },
        ] {
            let mut t = open();
            apply(&mut t, Some(OLD));
            assert!(close(&mut t, 300, &[NEW]).is_none());
            assert!(close(&mut t, 900, &[NEW]).is_none());
            assert!(t.step(f, |_| unreachable!()).1.is_none());
            assert!(t.visit.is_none());
            assert!(close(&mut t, 1300, &[NEW]).is_none());
        }
    }

    #[test]
    fn incomplete_or_unsettled_sample_restarts_the_confirmation_window() {
        let mut t = open();
        apply(&mut t, Some(OLD));
        assert!(close(&mut t, 300, &[NEW]).is_none());
        assert!(close(&mut t, 900, &[NEW]).is_none());
        assert!(t.step(idle(1250), |_| None).1.is_none());
        assert!(close(&mut t, 1400, &[NEW]).is_none());
        assert!(
            t.step(
                Frame {
                    settling: true,
                    ..idle(1750)
                },
                |_| unreachable!()
            )
            .1
            .is_none()
        );
        assert!(close(&mut t, 1900, &[NEW]).is_none());
        assert!(
            t.step(idle(2200), |_| Some(Look {
                head: 88,
                ink: Ink::new()
            }))
            .1
            .is_none()
        );
        assert!(close(&mut t, 2400, &[NEW]).is_none());
        assert!(close(&mut t, 2700, &[NEW]).is_some());
    }

    #[test]
    fn delayed_apply_must_belong_to_an_in_shop_request() {
        for late_start in [true, false] {
            let mut t = open();
            apply(&mut t, Some(OLD));
            if !late_start {
                t.visit.as_mut().unwrap().attach(A.0, 25);
            }
            assert!(close(&mut t, 300, &[NEW]).is_none());
            let v = t.visit.as_mut().unwrap();
            if late_start {
                v.attach(A.0, 25);
            }
            v.applied(A.0, 25, 800);
            assert!(close(&mut t, 1200, &[NEW]).is_none());
            assert!(close(&mut t, 1300, &[NEW]).is_none());
            let delta = close(&mut t, 1600, &[NEW]);
            assert_eq!(delta.is_some(), !late_start);
            assert!(close(&mut t, 4500, &[NEW]).is_none());
        }
    }

    #[test]
    fn later_native_outfit_cannot_reuse_an_old_removal_or_unmatched_request() {
        for id in [24, 25] {
            let mut t = open();
            apply(&mut t, Some(OLD));
            let v = t.visit.as_mut().unwrap();
            v.attach(A.0, 24);
            v.applied(A.0, id, 240);
            for now in [300, 900, 1200, 2200, 4500] {
                assert!(close(&mut t, now, if id == 24 { &[] } else { &[NEW] }).is_none());
            }
        }
    }

    #[test]
    fn conflicting_parlor_and_wardrobe_signals_cannot_write_or_compose() {
        let mut t = open();
        apply(&mut t, Some(OLD));
        let mixed = Frame {
            wardrobe: true,
            confirmed_wardrobe: true,
            parlor: true,
            ..idle(300)
        };
        assert_eq!(t.step(mixed, |_| unreachable!()), (true, None));
        assert!(t.visit.is_none());
    }
}
