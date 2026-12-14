use std::fs;
use std::path::PathBuf;

use bevy::audio::{AudioSinkPlayback, SpatialAudioSink, Volume};
use bevy::prelude::*;
use bevy::window::ExitSystems;

const FULL_LEVEL: f32 = 1.0;
const SETTINGS_DIRECTORY: &str = "Valefrio";
const SETTINGS_FILE: &str = "audio.cfg";
const SETTINGS_SEPARATOR: char = '=';

pub struct AudioMixerPlugin;

impl Plugin for AudioMixerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AudioMixer::load(settings_path()))
            .add_systems(
                Update,
                (
                    apply_mixer_levels.run_if(resource_changed::<AudioMixer>),
                    (start_delayed_sounds, fade_out_sounds),
                )
                    .chain(),
            )
            .add_systems(
                Last,
                save_mixer_on_exit
                    .after(ExitSystems)
                    .run_if(on_message::<AppExit>),
            );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundCategory {
    Music,
    Ambience,
    Effects,
}

impl SoundCategory {
    pub const ALL: [SoundCategory; 3] = [Self::Music, Self::Ambience, Self::Effects];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VolumeControl {
    Master,
    Category(SoundCategory),
}

impl VolumeControl {
    pub const ALL: [VolumeControl; 4] = [
        Self::Master,
        Self::Category(SoundCategory::Music),
        Self::Category(SoundCategory::Ambience),
        Self::Category(SoundCategory::Effects),
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Master => "Volume Geral",
            Self::Category(SoundCategory::Music) => "Música",
            Self::Category(SoundCategory::Ambience) => "Som Ambiente",
            Self::Category(SoundCategory::Effects) => "Efeitos Sonoros",
        }
    }

    const fn settings_key(self) -> &'static str {
        match self {
            Self::Master => "master",
            Self::Category(SoundCategory::Music) => "music",
            Self::Category(SoundCategory::Ambience) => "ambience",
            Self::Category(SoundCategory::Effects) => "effects",
        }
    }

    fn from_settings_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|control| control.settings_key() == key)
    }
}

#[derive(Resource)]
pub struct AudioMixer {
    master: f32,
    music: f32,
    ambience: f32,
    effects: f32,
    settings_path: Option<PathBuf>,
    unsaved: bool,
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self {
            master: FULL_LEVEL,
            music: FULL_LEVEL,
            ambience: FULL_LEVEL,
            effects: FULL_LEVEL,
            settings_path: None,
            unsaved: false,
        }
    }
}

impl AudioMixer {
    fn load(settings_path: Option<PathBuf>) -> Self {
        let mut mixer = settings_path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .map(|text| Self::from_settings_text(&text))
            .unwrap_or_default();
        mixer.settings_path = settings_path;
        mixer
    }

    fn from_settings_text(text: &str) -> Self {
        let mut mixer = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(SETTINGS_SEPARATOR) else {
                continue;
            };
            let Some(control) = VolumeControl::from_settings_key(key.trim()) else {
                continue;
            };
            let Ok(level) = value.trim().parse::<f32>() else {
                continue;
            };
            if level.is_finite() {
                mixer.set_level(control, level);
            }
        }
        mixer.unsaved = false;
        mixer
    }

    fn settings_text(&self) -> String {
        VolumeControl::ALL
            .into_iter()
            .map(|control| {
                format!(
                    "{} {SETTINGS_SEPARATOR} {:.2}\n",
                    control.settings_key(),
                    self.level(control)
                )
            })
            .collect()
    }

    pub fn level(&self, control: VolumeControl) -> f32 {
        match control {
            VolumeControl::Master => self.master,
            VolumeControl::Category(SoundCategory::Music) => self.music,
            VolumeControl::Category(SoundCategory::Ambience) => self.ambience,
            VolumeControl::Category(SoundCategory::Effects) => self.effects,
        }
    }

    pub fn set_level(&mut self, control: VolumeControl, level: f32) {
        let level = level.clamp(0.0, FULL_LEVEL);
        if level == self.level(control) {
            return;
        }
        match control {
            VolumeControl::Master => self.master = level,
            VolumeControl::Category(SoundCategory::Music) => self.music = level,
            VolumeControl::Category(SoundCategory::Ambience) => self.ambience = level,
            VolumeControl::Category(SoundCategory::Effects) => self.effects = level,
        }
        self.unsaved = true;
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.unsaved
    }

    pub fn save(&mut self) {
        self.unsaved = false;
        let Some(path) = &self.settings_path else {
            return;
        };
        if let Some(directory) = path.parent()
            && let Err(error) = fs::create_dir_all(directory)
        {
            warn!("Could not create {}: {error}", directory.display());
            return;
        }
        if let Err(error) = fs::write(path, self.settings_text()) {
            warn!("Could not save {}: {error}", path.display());
        }
    }

    pub fn forget_settings_file(&mut self) {
        self.settings_path = None;
    }

    fn effective_level(&self, category: SoundCategory) -> f32 {
        self.master * self.level(VolumeControl::Category(category))
    }

    pub fn mixed_sound(
        &self,
        sound: Handle<AudioSource>,
        category: SoundCategory,
        base_volume: f32,
        settings: PlaybackSettings,
    ) -> impl Bundle {
        let mixed = MixedSound {
            category,
            base_volume,
        };
        (
            AudioPlayer::new(sound),
            settings.with_volume(mixed.volume(self)),
            mixed,
        )
    }
}

#[derive(Component, Clone, Copy)]
pub struct MixedSound {
    category: SoundCategory,
    base_volume: f32,
}

impl MixedSound {
    fn volume(self, mixer: &AudioMixer) -> Volume {
        Volume::Linear(self.linear_volume(mixer))
    }

    fn linear_volume(self, mixer: &AudioMixer) -> f32 {
        self.base_volume * mixer.effective_level(self.category)
    }
}

#[derive(Component)]
pub struct FadeOut {
    seconds: f32,
    elapsed: f32,
}

impl FadeOut {
    pub fn over(seconds: f32) -> Self {
        Self {
            seconds,
            elapsed: 0.0,
        }
    }
}

#[derive(Component)]
pub struct StartDelay(Timer);

impl StartDelay {
    pub fn delayed(seconds: f32, settings: PlaybackSettings) -> (Self, PlaybackSettings) {
        (
            Self(Timer::from_seconds(seconds, TimerMode::Once)),
            PlaybackSettings {
                paused: true,
                ..settings
            },
        )
    }
}

fn start_delayed_sounds(
    mut commands: Commands,
    time: Res<Time>,
    mut delayed: Query<(
        Entity,
        &mut StartDelay,
        Option<&AudioSink>,
        Option<&SpatialAudioSink>,
    )>,
) {
    for (entity, mut delay, sink, spatial_sink) in &mut delayed {
        if !delay.0.tick(time.delta()).is_finished() {
            continue;
        }
        if let Some(sink) = sink {
            sink.play();
        } else if let Some(sink) = spatial_sink {
            sink.play();
        } else {
            continue;
        }
        commands.entity(entity).remove::<StartDelay>();
    }
}

type FadingSound = (
    Entity,
    &'static MixedSound,
    &'static mut FadeOut,
    Option<&'static mut AudioSink>,
    Option<&'static mut SpatialAudioSink>,
);

fn fade_out_sounds(
    mut commands: Commands,
    time: Res<Time>,
    mixer: Res<AudioMixer>,
    mut fading: Query<FadingSound>,
) {
    for (entity, sound, mut fade, sink, spatial_sink) in &mut fading {
        fade.elapsed += time.delta_secs();
        let remaining = 1.0 - fade.elapsed / fade.seconds;
        if remaining <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let volume = Volume::Linear(sound.linear_volume(&mixer) * remaining);
        if let Some(mut sink) = sink {
            sink.set_volume(volume);
        }
        if let Some(mut sink) = spatial_sink {
            sink.set_volume(volume);
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    let config_root = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config_root.join(SETTINGS_DIRECTORY).join(SETTINGS_FILE))
}

fn apply_mixer_levels(
    mixer: Res<AudioMixer>,
    mut sinks: Query<(&MixedSound, &mut AudioSink)>,
    mut spatial_sinks: Query<(&MixedSound, &mut SpatialAudioSink)>,
) {
    for (sound, mut sink) in &mut sinks {
        sink.set_volume(sound.volume(&mixer));
    }
    for (sound, mut sink) in &mut spatial_sinks {
        sink.set_volume(sound.volume(&mixer));
    }
}

fn save_mixer_on_exit(mut mixer: ResMut<AudioMixer>) {
    if mixer.has_unsaved_changes() {
        mixer.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_levels_load_back_unchanged() {
        let mut mixer = AudioMixer::default();
        mixer.set_level(VolumeControl::Master, 0.85);
        mixer.set_level(VolumeControl::Category(SoundCategory::Effects), 0.4);
        let loaded = AudioMixer::from_settings_text(&mixer.settings_text());
        for control in VolumeControl::ALL {
            assert_eq!(loaded.level(control), mixer.level(control));
        }
        assert!(!loaded.has_unsaved_changes());
    }

    #[test]
    fn invalid_lines_keep_full_volume_and_levels_are_clamped() {
        let loaded =
            AudioMixer::from_settings_text("master = 3\nmusic = abc\nunknown = 0.1\neffects");
        assert_eq!(loaded.level(VolumeControl::Master), FULL_LEVEL);
        for category in SoundCategory::ALL {
            assert_eq!(loaded.level(VolumeControl::Category(category)), FULL_LEVEL);
        }
    }

    #[test]
    fn missing_settings_file_starts_at_full_volume() {
        let loaded = AudioMixer::load(Some(PathBuf::from("does/not/exist/audio.cfg")));
        for control in VolumeControl::ALL {
            assert_eq!(loaded.level(control), FULL_LEVEL);
        }
    }
}
