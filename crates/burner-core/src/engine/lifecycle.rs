use super::{e, non_empty, BurnerEngine, Result};
use crate::model::*;
use crate::paths::validate_slug;
use crate::storage::next_id;
use crate::time::{now_rfc3339, unix_now};
use std::fs;

impl BurnerEngine {
    fn fresh_state(
        &self,
        change_id: String,
        title: String,
        assumptions: Vec<String>,
        now: &str,
    ) -> BurnerState {
        let mut state = BurnerState::new(change_id, title, now.to_string());
        state.control_plane.configured = self.control_plane_url.is_some();
        state.control_plane.url = self.control_plane_url.clone();
        for (i, text) in assumptions.into_iter().enumerate() {
            state.assumptions.push(Assumption {
                id: next_id("asm", i),
                text,
                phase: Phase::Discovery,
                recorded_at: now.to_string(),
            });
        }
        state
    }

    fn load_existing(&self) -> Result<BurnerState> {
        let state = self
            .storage
            .load_state()
            .map_err(|err| format!("state unreadable: {err}"))?;
        if state.schema_version != SCHEMA_VERSION {
            return Err(format!(
                "state schema {} is not supported (expected {SCHEMA_VERSION})",
                state.schema_version
            ));
        }
        Ok(state)
    }

    /// Loads state, auto-initializing a change when none exists.
    fn load_or_init(&self) -> Result<BurnerState> {
        if self.storage.state_exists() {
            return self.load_existing();
        }
        let now = now_rfc3339();
        let state = self.fresh_state(
            format!("chg-{}", unix_now()),
            "auto-initialized change".into(),
            vec!["Change auto-initialized on first burner call; title to be refined from the request.".into()],
            &now,
        );
        self.storage.save_state(&state).map_err(e)?;
        self.audit(
            &now,
            "burner_init",
            &format!("Auto-initialized {}", state.change_id),
        )?;
        Ok(state)
    }

    pub(super) fn mutate<T>(
        &self,
        event: &str,
        f: impl FnOnce(&mut BurnerState, &str) -> Result<(T, String)>,
    ) -> Result<T> {
        let _lock = self.storage.lock().map_err(e)?;
        let mut state = self.load_or_init()?;
        let now = now_rfc3339();
        let (out, summary) = f(&mut state, &now)?;
        state.updated_at = now.clone();
        state.revision_counter += 1;
        self.storage.save_state(&state).map_err(e)?;
        self.audit(&now, event, &summary)?;
        Ok(out)
    }

    pub fn state(&self) -> Result<BurnerState> {
        if self.storage.state_exists() {
            return self.load_or_init();
        }
        let _lock = self.storage.lock().map_err(e)?;
        self.load_or_init()
    }

    /// Starts a change. A completed change is archived; an active one cannot be replaced.
    pub fn init(
        &self,
        change_id: String,
        title: String,
        assumptions: Vec<String>,
    ) -> Result<BurnerState> {
        validate_slug(&change_id)?;
        let _lock = self.storage.lock().map_err(e)?;
        let now = now_rfc3339();
        if let Some(existing) = self.settle_existing(&change_id)? {
            return Ok(existing);
        }
        let state = self.fresh_state(change_id.clone(), title.clone(), assumptions, &now);
        self.storage.save_state(&state).map_err(e)?;
        self.audit(
            &now,
            "burner_init",
            &format!("Initialized change {change_id}: {title}"),
        )?;
        Ok(state)
    }

    /// Returns the existing state when it already is the active `change_id`; archives a completed one.
    fn settle_existing(&self, change_id: &str) -> Result<Option<BurnerState>> {
        if !self.storage.state_exists() {
            return Ok(None);
        }
        let existing = self.load_or_init()?;
        let auto = existing.title == "auto-initialized change" && existing.revision_counter == 0;
        if existing.change_id == change_id && !existing.completed {
            return Ok(Some(existing));
        }
        if !existing.completed && !auto {
            return Err(format!(
                "change {} is still in Phase {}; one burner instance per change: complete it first",
                existing.change_id,
                existing.current_phase.number()
            ));
        }
        if existing.completed {
            let dir = self
                .storage
                .burner_dir
                .join("archive")
                .join(&existing.change_id);
            fs::create_dir_all(&dir).map_err(e)?;
            fs::copy(self.storage.state_path(), dir.join("state.json")).map_err(e)?;
        }
        Ok(None)
    }

    pub fn record_assumption(&self, text: String) -> Result<String> {
        non_empty("text", &text)?;
        self.mutate("assumption_record", |s, now| {
            let id = next_id("asm", s.assumptions.len());
            s.assumptions.push(Assumption {
                id: id.clone(),
                text,
                phase: s.current_phase,
                recorded_at: now.into(),
            });
            Ok((id.clone(), format!("Assumption {id}")))
        })
    }
}
