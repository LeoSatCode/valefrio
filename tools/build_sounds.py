import math
import sys
import wave
from pathlib import Path

import bpy
import numpy as np

SAMPLE_RATE = 44100
PEAK_LEVEL = 0.7

GREAT_SWORD_SWING = {
    "file_name": "great_sword_swing",
    "seed": 17,
    "duration": 0.62,
    "peak_time": 0.3,
    "attack_curve": 2.2,
    "release_curve": 1.6,
    "low_hz": 170.0,
    "high_hz": 520.0,
    "resonance": 2.4,
    "body_hz": 70.0,
    "body_mix": 0.35,
    "air_mix": 0.18,
}

SOUNDS = [GREAT_SWORD_SWING]


def envelope(times, spec):
    peak = spec["peak_time"]
    duration = spec["duration"]
    rising = np.clip(times / peak, 0.0, 1.0) ** spec["attack_curve"]
    falling = np.clip((duration - times) / (duration - peak), 0.0, 1.0) ** spec["release_curve"]
    return np.where(times < peak, rising, falling)


def sweep(times, spec):
    peak = spec["peak_time"]
    duration = spec["duration"]
    position = np.where(times < peak, times / peak, 1.0 - (times - peak) / (duration - peak))
    smooth = 0.5 - 0.5 * np.cos(np.clip(position, 0.0, 1.0) * math.pi)
    return spec["low_hz"] + (spec["high_hz"] - spec["low_hz"]) * smooth


def band_pass(signal, centers, resonance):
    filtered = np.zeros_like(signal)
    x1 = x2 = y1 = y2 = 0.0
    for index, (sample, center) in enumerate(zip(signal, centers)):
        omega = 2.0 * math.pi * center / SAMPLE_RATE
        alpha = math.sin(omega) / (2.0 * resonance)
        norm = 1.0 + alpha
        b0 = alpha / norm
        b2 = -alpha / norm
        a1 = -2.0 * math.cos(omega) / norm
        a2 = (1.0 - alpha) / norm
        output = b0 * sample + b2 * x2 - a1 * y1 - a2 * y2
        x2, x1 = x1, sample
        y2, y1 = y1, output
        filtered[index] = output
    return filtered


def low_pass(signal, cutoff_hz):
    coefficient = math.exp(-2.0 * math.pi * cutoff_hz / SAMPLE_RATE)
    filtered = np.zeros_like(signal)
    previous = 0.0
    for index, sample in enumerate(signal):
        previous = (1.0 - coefficient) * sample + coefficient * previous
        filtered[index] = previous
    return filtered


def normalized(signal):
    return signal / np.max(np.abs(signal)) * PEAK_LEVEL


def synthesize_swing(spec):
    rng = np.random.default_rng(spec["seed"])
    count = int(spec["duration"] * SAMPLE_RATE)
    times = np.arange(count) / SAMPLE_RATE
    noise = rng.standard_normal(count)
    whoosh = normalized(band_pass(noise, sweep(times, spec), spec["resonance"]))
    body = normalized(low_pass(low_pass(rng.standard_normal(count), spec["body_hz"]), spec["body_hz"]))
    air = normalized(band_pass(rng.standard_normal(count), sweep(times, spec) * 6.0, 0.8))
    mix = whoosh + spec["body_mix"] * body + spec["air_mix"] * air
    return normalized(mix * envelope(times, spec))


def write_wav(path, signal):
    samples = (signal * 32767.0).astype(np.int16)
    with wave.open(str(path), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(SAMPLE_RATE)
        file.writeframes(samples.tobytes())


def convert_to_ogg(wav_path, ogg_path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.sequence_editor_create()
    strip = scene.sequence_editor.strips.new_sound("sound", str(wav_path), 1, 1)
    scene.frame_start = 1
    scene.frame_end = strip.frame_final_end
    scene.render.ffmpeg.audio_mixrate = SAMPLE_RATE
    bpy.ops.sound.mixdown(
        filepath=str(ogg_path),
        container="OGG",
        codec="VORBIS",
        format="S16",
        mixrate=SAMPLE_RATE,
        accuracy=1024,
    )


args = sys.argv[sys.argv.index("--") + 1 :]
output_dir = Path(args[0]).resolve()
output_dir.mkdir(parents=True, exist_ok=True)

for spec in SOUNDS:
    wav_path = output_dir / f"{spec['file_name']}.wav"
    ogg_path = output_dir / f"{spec['file_name']}.ogg"
    write_wav(wav_path, synthesize_swing(spec))
    convert_to_ogg(wav_path, ogg_path)
    wav_path.unlink()
    print(f"EXPORTED {ogg_path}")
