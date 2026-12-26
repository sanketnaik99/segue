use super::*;
use gpui::WindowBackgroundAppearance;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Finish {
    Opaque,
    #[default]
    SoftFrost,
    Glass,
}

impl Finish {
    pub(crate) fn background(self) -> WindowBackgroundAppearance {
        match self {
            Self::Opaque => WindowBackgroundAppearance::Opaque,
            _ => WindowBackgroundAppearance::Blurred,
        }
    }

    pub(crate) fn alpha(self) -> f32 {
        match self {
            Self::Opaque => 1.,
            Self::SoftFrost => 0.78,
            Self::Glass => 0.60,
        }
    }

    // Composite over the window tint without dimming any child controls.
    pub(crate) fn workspace(self) -> gpui::Rgba {
        rgb(DEEP).alpha(match self {
            Self::Opaque => 1.,
            Self::SoftFrost => 0.64,
            Self::Glass => 0.5,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Appearance {
    pub finish: Finish,
    pub compact: bool,
    pub hide_art: bool,
}

impl Appearance {
    pub fn load() -> io::Result<Self> {
        match fs::read(settings_path()?.with_file_name("appearance.json")) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    fn save(self) -> io::Result<()> {
        let path = settings_path()?.with_file_name("appearance.json");
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, serde_json::to_vec(&self)?)
    }
}

impl Preview {
    pub fn finish(&self) -> Finish {
        if self.transparency {
            self.appearance.finish
        } else {
            Finish::Opaque
        }
    }

    pub fn set_appearance(&mut self, next: Appearance, window: &Window, cx: &mut Context<Self>) {
        if !self.simulated
            && let Err(err) = next.save()
        {
            self.appearance_error = Some(format!("Could not save appearance. {err}"));
        } else {
            let before = self.finish();
            self.appearance = next;
            if before != self.finish() {
                window.set_background_appearance(self.finish().background());
            }
            self.appearance_error = None;
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frost_respects_system_policy_and_preserves_choice() {
        let mut view = Preview::default();
        assert_eq!(view.finish(), Finish::Opaque);
        view.transparency = true;
        assert_eq!(view.finish(), Finish::SoftFrost);
        let alpha = view.finish().alpha();
        assert!((alpha + (1. - alpha) * view.finish().workspace().a - 0.92).abs() < 0.01);
        for finish in [Finish::Opaque, Finish::SoftFrost, Finish::Glass] {
            let settings = Appearance {
                finish,
                compact: true,
                hide_art: true,
            };
            let json = serde_json::to_vec(&settings).unwrap();
            assert_eq!(
                serde_json::from_slice::<Appearance>(&json).unwrap(),
                settings
            );
        }
    }
}
