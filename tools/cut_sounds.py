import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

SAMPLE_RATE = 48000
PEAK_DBFS = -1.0
PRE_ROLL = 0.01
FADE_IN = 0.003
SOURCES = Path(__file__).resolve().parent / "sound_sources" / "freesound"

WOOD = "635054__sillygrizzlies__barefoot-walking-footsteps-on-wood.wav"
CRAWL_SLAPS = "260824__iccleste__baby-crawling-on-laminate.wav"
NAILS = "406662__tlcolbe__tapping-nails-off-table_more-spread-out.wav"
SKITTER = "208654__luckylittleraven__dogskitter.wav"
BOOTS_ON_STONE = "521590__fission9__hiking-boot-footsteps-on-stone.wav"
BOOTS_ON_CONCRETE = "813622__securesubset__footsteps-stone-rock-concrete-cement.wav"
BARE_FEET_ON_STONE = "245938__sophiehall3535__bare-feet-light.wav"
BARE_FEET_RUNNING = "272287__sturmankin__concrete_01c_barefeet_run.wav"

DENOISED_SOURCES = {
    BARE_FEET_RUNNING: "afftdn=nf=-45,highpass=f=80",
}
STONE_ROOM_REFLECTIONS = ((0.007, 0.35), (0.013, 0.27), (0.021, 0.2), (0.031, 0.15), (0.043, 0.1))
STONE_ROOM_TAIL_SECONDS = 0.4
STONE_ROOM_TAIL_DECAY = 0.085
STONE_ROOM_TAIL_GAIN = 0.05
STONE_ROOM_TAIL_CUTOFF_HZ = 3500.0
STONE_ROOM_SEED = 11
STONE_STEP_LOUDNESS_DBFS = -23.0


def layer(source, start, length, pitch=1.0, gain=1.0, delay=0.0):
    return {"source": source, "start": start, "length": length, "pitch": pitch, "gain": gain, "delay": delay}


def single_hits(takes, length):
    return [[layer(source, start, length)] for source, start in takes]


def crawl_pads():
    slaps = [4.479, 6.232, 6.518, 7.097, 5.951]
    clicks = [0.691, 1.851, 0.79, 1.949, 0.583]
    return [
        [layer(CRAWL_SLAPS, slap, 0.18, pitch=0.6), layer(NAILS, click, 0.06, pitch=0.85, gain=0.5, delay=0.015)]
        for slap, click in zip(slaps, clicks)
    ]


def dash_strides():
    bursts = [0.475, 0.927, 1.909, 2.369]
    slaps = [6.232, 6.518, 7.097, 5.951]
    return [
        [layer(SKITTER, burst, 0.3, pitch=0.8), layer(CRAWL_SLAPS, slap, 0.18, pitch=0.5, gain=0.7)]
        for burst, slap in zip(bursts, slaps)
    ]


BOOT_STONE_TAKES = [
    (BOOTS_ON_STONE, 0.097),
    (BOOTS_ON_CONCRETE, 1.044),
    (BOOTS_ON_STONE, 0.693),
    (BOOTS_ON_CONCRETE, 2.21),
    (BOOTS_ON_STONE, 1.257),
    (BOOTS_ON_CONCRETE, 0.035),
    (BOOTS_ON_STONE, 1.808),
    (BOOTS_ON_STONE, 2.397),
]
BAREFOOT_STONE_TAKES = [
    (BARE_FEET_ON_STONE, 0.237),
    (BARE_FEET_RUNNING, 10.781),
    (BARE_FEET_ON_STONE, 0.698),
    (BARE_FEET_RUNNING, 12.513),
    (BARE_FEET_ON_STONE, 1.336),
    (BARE_FEET_RUNNING, 17.67),
    (BARE_FEET_ON_STONE, 2.011),
    (BARE_FEET_ON_STONE, 2.477),
]
STONE_ROOM_SOUNDS = {"footsteps/boot_stone_step", "footsteps/barefoot_stone_step"}

SOUNDS = {
    "footsteps/boot_stone_step": single_hits(BOOT_STONE_TAKES, 0.25),
    "footsteps/barefoot_stone_step": single_hits(BAREFOOT_STONE_TAKES, 0.2),
    "footsteps/barefoot_wood_step": single_hits([(WOOD, start) for start in [3.186, 43.701, 19.82, 28.414, 35.419]], 0.25),
    "creatures/lurker_crawl_step": crawl_pads(),
    "creatures/lurker_dash_step": dash_strides(),
}


def decode(ffmpeg, name):
    command = [ffmpeg, "-v", "error", "-i", str(SOURCES / name), "-ac", "1", "-ar", str(SAMPLE_RATE)]
    if name in DENOISED_SOURCES:
        command += ["-af", DENOISED_SOURCES[name]]
    command += ["-f", "f32le", "-"]
    return np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, dtype=np.float32)


def render_layer(audio, spec):
    first = int((spec["start"] - PRE_ROLL) * SAMPLE_RATE)
    piece = audio[first:first + int(spec["length"] * SAMPLE_RATE)].astype(np.float64)
    count = int(len(piece) / spec["pitch"])
    piece = np.interp(np.arange(count) * spec["pitch"], np.arange(len(piece)), piece)
    fade_in = int(FADE_IN * SAMPLE_RATE)
    piece[:fade_in] *= np.linspace(0.0, 1.0, fade_in)
    tail = np.linspace(0.0, 1.0, count) ** 2
    piece *= np.cos(tail * np.pi / 2.0)
    piece /= np.max(np.abs(piece))
    return np.concatenate([np.zeros(int(spec["delay"] * SAMPLE_RATE)), piece * spec["gain"]])


def render(layers, sources):
    pieces = [render_layer(sources[spec["source"]], spec) for spec in layers]
    mix = np.zeros(max(len(piece) for piece in pieces))
    for piece in pieces:
        mix[:len(piece)] += piece
    return mix / np.max(np.abs(mix)) * 10.0 ** (PEAK_DBFS / 20.0)


def stone_room_response():
    count = int(STONE_ROOM_TAIL_SECONDS * SAMPLE_RATE)
    response = np.zeros(count)
    response[0] = 1.0
    for delay, gain in STONE_ROOM_REFLECTIONS:
        response[int(delay * SAMPLE_RATE)] += gain
    times = np.arange(count) / SAMPLE_RATE
    noise = np.random.default_rng(STONE_ROOM_SEED).standard_normal(count)
    coefficient = np.exp(-2.0 * np.pi * STONE_ROOM_TAIL_CUTOFF_HZ / SAMPLE_RATE)
    darkened = np.zeros(count)
    previous = 0.0
    for index, sample in enumerate(noise):
        previous = (1.0 - coefficient) * sample + coefficient * previous
        darkened[index] = previous
    darkened /= np.max(np.abs(darkened))
    onset = int(STONE_ROOM_REFLECTIONS[0][0] * SAMPLE_RATE)
    tail = darkened * np.exp(-times / STONE_ROOM_TAIL_DECAY) * STONE_ROOM_TAIL_GAIN
    response[onset:] += tail[:count - onset]
    return response


def in_stone_room(signal):
    wet = np.convolve(signal, stone_room_response())
    loudness = np.sqrt(np.mean(wet * wet))
    wet *= 10.0 ** (STONE_STEP_LOUDNESS_DBFS / 20.0) / loudness
    peak_limit = 10.0 ** (PEAK_DBFS / 20.0)
    return np.clip(wet, -peak_limit, peak_limit)


def encode(ffmpeg, signal, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    command = [ffmpeg, "-v", "error", "-y", "-f", "f32le", "-ar", str(SAMPLE_RATE), "-ac", "1", "-i", "-",
               "-c:a", "libvorbis", "-q:a", "6", str(path)]
    subprocess.run(command, input=signal.astype(np.float32).tobytes(), check=True)


def main():
    args = sys.argv[1:]
    output_dir = Path(args[0]).resolve()
    ffmpeg = args[1] if len(args) > 1 else shutil.which("ffmpeg")
    if ffmpeg is None:
        sys.exit("ffmpeg not found: pass its path as the second argument")
    names = {spec["source"] for variants in SOUNDS.values() for layers in variants for spec in layers}
    sources = {name: decode(ffmpeg, name) for name in names}
    for prefix, variants in SOUNDS.items():
        for index, layers in enumerate(variants):
            path = output_dir / f"{prefix}_{index}.ogg"
            signal = render(layers, sources)
            if prefix in STONE_ROOM_SOUNDS:
                signal = in_stone_room(signal)
            encode(ffmpeg, signal, path)
            print(f"EXPORTED {path}")


main()
