use crate::ConnectionState;
pub const ROLES: [&str; 3] = ["Console", "Multimedia", "Communications"];
pub const TARGETS: [&str; 3] = ["Game", "Chat", "Speakers"];
pub type Selection = [Option<String>; 3];
#[derive(Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub state: &'static str,
}
#[derive(Default, Debug)]
pub struct Playback {
    pub devices: Vec<Device>,
    pub defaults: Selection,
}

impl Playback {
    pub fn label(&self, id: &Option<String>) -> &str {
        let Some(id) = id else { return "(none)" };
        self.devices
            .iter()
            .find(|d| d.id == *id)
            .map_or("Unavailable", |d| d.name.as_str())
    }
    pub fn available(&self, id: &str) -> bool {
        self.devices
            .iter()
            .filter(|d| d.id == id && d.state == "active")
            .count()
            == 1
    }
    /// Slots are Console, Multimedia and Communications. None means leave that role alone.
    pub fn preview(
        &self,
        link: ConnectionState,
        selected: &Selection,
    ) -> Result<Selection, String> {
        let targets = match link {
            ConnectionState::Unknown => {
                return Err("Wireless status unknown. Check the receiver and refresh.".into());
            }
            ConnectionState::Connected => [0, 0, 1],
            ConnectionState::Disconnected => [2; 3],
        };
        for index in targets {
            let target = TARGETS[index];
            let Some(id) = &selected[index] else {
                return Err(format!("Choose an output for {target}."));
            };
            if !self.available(id) {
                return Err(format!(
                    "{target} unavailable or ambiguous. Choose another output."
                ));
            }
            if selected
                .iter()
                .filter(|choice| choice.as_ref() == Some(id))
                .count()
                != 1
            {
                return Err(format!("Choose a separate output for {target}."));
            }
        }
        Ok(std::array::from_fn(|role| {
            let wanted = &selected[targets[role]];
            if self.defaults[role] == *wanted {
                None
            } else {
                wanted.clone()
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ConnectionState::*;
    fn picks(ids: [&str; 3]) -> Selection {
        ids.map(|id| Some(id.into()))
    }
    fn setup() -> (Playback, Selection) {
        let ids = ["game", "chat", "desk"];
        (
            Playback {
                devices: ids
                    .map(|id| Device {
                        id: id.into(),
                        name: "Speakers".into(),
                        state: "active",
                    })
                    .into(),
                defaults: Default::default(),
            },
            picks(ids),
        )
    }
    #[test]
    fn same_endpoints_opposite_power_states() {
        let (mut p, s) = setup();
        for (link, expected) in [
            (Connected, ["game", "game", "chat"]),
            (Disconnected, ["desk"; 3]),
        ] {
            p.defaults = Default::default();
            assert_eq!(p.preview(link, &s), Ok(picks(expected)));
            p.defaults = picks(expected);
            assert_eq!(p.preview(link, &s), Ok(Default::default()));
        }
        p.defaults = picks(["game", "desk", "chat"]);
        assert_eq!(
            p.preview(Connected, &s),
            Ok([None, Some("game".into()), None])
        );
    }
    #[test]
    fn waits_for_required_targets_only() {
        for i in 0..3 {
            let (mut p, mut s) = setup();
            let link = if i == 2 { Disconnected } else { Connected };
            p.devices.remove(i);
            assert!(p.preview(link, &s).is_err());
            assert!(
                p.preview(if i == 2 { Connected } else { Disconnected }, &s)
                    .is_ok()
            );
            s[i] = None;
            assert!(p.preview(link, &s).is_err());
        }
    }
    #[test]
    fn uncertain_or_conflicting_choices_never_route() {
        let (mut p, s) = setup();
        assert!(p.preview(Unknown, &s).is_err());
        assert!(
            p.preview(Connected, &picks(["game", "game", "desk"]))
                .is_err()
        );
        assert!(
            p.preview(Disconnected, &picks(["game", "chat", "chat"]))
                .is_err()
        );
        p.devices[1].id = "desk".into();
        assert!(p.preview(Disconnected, &s).is_err());
    }
}
