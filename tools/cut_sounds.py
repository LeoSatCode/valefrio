import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

SAMPLE_RATE = 48000
PEAK_DBFS = -1.0
PRE_ROLL = 0.01
FADE_IN = 0.003
SOUND_SOURCES = Path(__file__).resolve().parent / "sound_sources"
SOURCES = SOUND_SOURCES / "freesound"
LOOP_LOUDNESS_DBFS = -20.0

WOOD = "635054__sillygrizzlies__barefoot-walking-footsteps-on-wood.wav"
CRAWL_SLAPS = "260824__iccleste__baby-crawling-on-laminate.wav"
NAILS = "406662__tlcolbe__tapping-nails-off-table_more-spread-out.wav"
SKITTER = "208654__luckylittleraven__dogskitter.wav"
BOOTS_ON_STONE = "521590__fission9__hiking-boot-footsteps-on-stone.wav"
BOOTS_ON_CONCRETE = "813622__securesubset__footsteps-stone-rock-concrete-cement.wav"
BARE_FEET_ON_STONE = "245938__sophiehall3535__bare-feet-light.wav"
BARE_FEET_RUNNING = "272287__sturmankin__concrete_01c_barefeet_run.wav"
DUNGEON_AIR = "530161__flamiffer__dungeon-air_60s-115s.flac"
WIND_DRONE = "454356__kyles__wind-drone-howl-tunnel-stairwell5-eerie.flac"
CAVE_DRIPS = "177958__sclolex__water-dripping-in-cave.wav"
GRAVEL_DEBRIS = "569746__sheyvan__gravel-stone-dirt-debris-falling-small-1-13.wav"
STONE_CRUMBLE = "521956__kastenfrosch__stone-crumble-2.ogg"
STONES_FALLING = "567251__iwanplays__stones-falling.wav"
MAPLE_FIRE = "519520__nivatius__maple-fire.mp3"
OPEN_PLAIN_WIND = "697217__dhallcomposer__open-plain-wind.mp3"
ALEMBIC_BUBBLING = "533147__mattfinarelli__bubbling.mp3"
CROW_RAVEN = "512780__iwanplays__crow-or-raven-2.mp3"
CROW_CAW = "813115__qubodup__crow-caw.mp3"
WOOD_CREAK_SHORT = "506665__rudmer-rotteveel__wood-creak-single-v10.mp3"
WOOD_CREAK_LONG = "618085__sit-walk__wood-creak-1.mp3"
BELLOWS_PUFF = "368498__lensson__bellows.mp3"
ANVIL_STRIKE = "../user_anvil_strike.mp3"
PUDDLE_STEPS = "../pixabay_puddle_step_290821.mp3"
DIRT_STEPS = "../pixabay_footsteps_dirt_01_73777.mp3"
GLASS_CLINK = "852571__attakat__glass-bottles-tapping.mp3"
PARCHMENT = "753281__vrymaa__parchment.mp3"
CANVAS_FLAP = "330638__leonelmail__cloth-flapping-thickly.mp3"
INFIRMARY_COUGH = "407839__bobtheross__coughing.mp3"
POLAR_WIND = "521820__fission9__polar-wind.mp3"
PANTING = "395563__soundsforhim__panting.mp3"
PAIN_GRUNTS = "610998__unfa__medium-male-pain-grunts.mp3"
MALE_DEATH = "173126__replix__death-sound-male.mp3"
ZOMBIE_DEATH = "555412__tonsil5__zombie-death-1.mp3"
DYING_MONSTER = "396046__rezidentevil__dying-monster.mp3"
MALE_GRUNTS = "256603__kodack__male-grunts.mp3"
DEMON_SCREAM = "435651__wakerone__zombie-demon-scream.mp3"
LUNGE_GRUNTS = "517848__mf-gloom__grunt-lunge.mp3"
MONSTER_BITE = "467701__lucasduff__monster-bite.mp3"
FLESH_BITES = "155973__mrpokephile__zombie-flesh-bites.mp3"
BLADE_DROPS = "434332__draftcraft__metal-blade-drop.mp3"
PLANKS_CLATTERING = "478238__fission9__planks-clattering.mp3"
CHICKEN_STABS = "870738__challsmith__knife-stabs-into-chicken-breasts-1.mp3"
FLESH_SLASHES = "635046__sillygrizzlies__flesh-slice-and-slash.mp3"
GORE_IMPACT = "641046__magnuswaker__gore-impact-lot-of-heart.mp3"
KENNEY_RPG = "../kenney_rpg/"
KENNEY_IMPACT = "../kenney_impact/"
MEATY_SWORD_HITS = [
    "877025__qubodup__meat-slime-hit-layer-1.mp3",
    "877026__qubodup__meat-slime-hit-layer-2.mp3",
    "877027__qubodup__meat-slime-hit-layer-3.mp3",
]
MEATY_SPLOSH = "528834__magnuswaker__meaty-splosh.mp3"
LURKER_REVEAL_CAPTURE = "../screen_recordings/lurker_reveal_capture.wav"

SOURCE_FILTERS = {
    BARE_FEET_RUNNING: "afftdn=nf=-45,highpass=f=80",
    GRAVEL_DEBRIS: "lowpass=f=3000",
    STONE_CRUMBLE: "lowpass=f=3000",
    STONES_FALLING: "lowpass=f=2200",
    CROW_RAVEN: "lowpass=f=2400",
    PUDDLE_STEPS: "afftdn=nf=-36,highpass=f=120",
    CROW_CAW: "lowpass=f=2400",
    WOOD_CREAK_SHORT: "lowpass=f=2200",
    WOOD_CREAK_LONG: "lowpass=f=2200",
    BELLOWS_PUFF: "lowpass=f=2400",
    CANVAS_FLAP: "lowpass=f=2200",
    INFIRMARY_COUGH: "lowpass=f=2400",
    POLAR_WIND: "lowpass=f=1800",
}
STONE_ROOM_REFLECTIONS = ((0.007, 0.35), (0.013, 0.27), (0.021, 0.2), (0.031, 0.15), (0.043, 0.1))
STONE_ROOM_TAIL_SECONDS = 0.4
STONE_ROOM_TAIL_DECAY = 0.085
STONE_ROOM_TAIL_GAIN = 0.05
STONE_ROOM_TAIL_CUTOFF_HZ = 3500.0
STONE_ROOM_SEED = 11
STONE_STEP_LOUDNESS_DBFS = -23.0


def layer(source, start, length, pitch=1.0, gain=1.0, delay=0.0, fade_in=FADE_IN):
    return {
        "source": source,
        "start": start,
        "length": length,
        "pitch": pitch,
        "gain": gain,
        "delay": delay,
        "fade_in": fade_in,
    }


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


def short_sword_body_hits():
    takes = [(0, 21.53, 1.52), (1, 38.1, 4.86), (2, 28.15, 9.31)]
    return [
        [
            layer(MEATY_SWORD_HITS[hit], 0.01, 0.35),
            layer(FLESH_SLASHES, tear, 0.5, pitch=0.95, gain=0.9),
            layer(CHICKEN_STABS, stab, 0.3, pitch=0.9, gain=0.5),
            layer(MEATY_SPLOSH, 0.03, 0.35, gain=0.4, delay=0.02),
        ]
        for hit, tear, stab in takes
    ]


def great_sword_body_hits():
    takes = [(0, 28.15, 3.34), (1, 21.53, 11.99), (2, 38.1, 14.06)]
    return [
        [
            layer(MEATY_SWORD_HITS[hit], 0.01, 0.4, pitch=0.8),
            layer(FLESH_SLASHES, tear, 0.7, pitch=0.85, gain=0.95),
            layer(CHICKEN_STABS, stab, 0.35, pitch=0.75, gain=0.55),
            layer(MEATY_SPLOSH, 0.03, 0.4, pitch=0.75, gain=0.5, delay=0.02),
            layer(GORE_IMPACT, 0.01, 0.5, pitch=0.8, gain=0.45, delay=0.025),
        ]
        for hit, tear, stab in takes
    ]


def kenney(name, pitch=1.0, gain=1.0, delay=0.0, length=1.0):
    return layer(KENNEY_RPG + name, 0.01, length, pitch=pitch, gain=gain, delay=delay)


def impact(name, pitch=1.0, gain=1.0, delay=0.0, length=0.6):
    return layer(KENNEY_IMPACT + name, 0.0, length, pitch=pitch, gain=gain, delay=delay)


def short_sword_shield_hits():
    return [
        [
            kenney("chop.ogg", pitch=pitch, length=0.45),
            impact(f"impactWood_medium_00{take}.ogg", gain=0.85),
            impact(f"impactMetal_light_00{take}.ogg", pitch=1.1, gain=0.4, delay=0.005, length=0.5),
        ]
        for take, pitch in ((0, 1.05), (1, 1.0), (2, 1.1))
    ]


def great_sword_shield_hits():
    return [
        [
            kenney("chop.ogg", pitch=pitch, length=0.55),
            impact(f"impactWood_heavy_00{take}.ogg", pitch=0.85, gain=0.95, length=0.7),
            impact(f"impactMetal_medium_00{take}.ogg", pitch=0.8, gain=0.45, delay=0.008, length=0.7),
        ]
        for take, pitch in ((0, 0.8), (1, 0.75), (2, 0.85))
    ]


def boot_dirt_steps():
    takes = [
        (8.64, 0.26, 1.0),
        (9.68, 0.26, 0.98),
        (10.79, 0.26, 1.02),
        (11.83, 0.26, 0.97),
        (13.14, 0.24, 1.0),
    ]
    return [[layer(DIRT_STEPS, start, length, pitch=pitch)] for start, length, pitch in takes]


def boot_water_steps():
    takes = [
        (0.34, 0.28, 0.96),
        (0.89, 0.27, 1.0),
        (1.44, 0.31, 0.98),
        (1.98, 0.28, 1.02),
        (2.34, 0.25, 0.95),
    ]
    return [[layer(PUDDLE_STEPS, start, length, pitch=pitch)] for start, length, pitch in takes]


def barefoot_water_steps():
    takes = [
        (0.34, 0.26, 1.12),
        (0.89, 0.25, 1.16),
        (1.44, 0.28, 1.14),
        (1.98, 0.25, 1.18),
        (2.34, 0.23, 1.12),
    ]
    return [[layer(PUDDLE_STEPS, start, length, pitch=pitch)] for start, length, pitch in takes]


def barefoot_dirt_steps():
    return [
        [
            layer(
                KENNEY_IMPACT + f"footstep_grass_00{take}.ogg",
                0.022,
                0.22,
                pitch=1.05,
                fade_in=0.028,
            ),
            layer(
                KENNEY_IMPACT + f"footstep_grass_00{(take + 1) % 5}.ogg",
                0.024,
                0.22,
                pitch=1.22,
                gain=0.65,
                delay=0.032,
                fade_in=0.035,
            ),
        ]
        for take in range(5)
    ]


EQUIP_SOUNDS = {
    "equipment/short_sword_equip": [
        [kenney("drawKnife1.ogg"), kenney("beltHandle1.ogg", gain=0.35, delay=0.05)],
        [kenney("drawKnife2.ogg"), kenney("beltHandle2.ogg", gain=0.35, delay=0.05)],
    ],
    "equipment/great_sword_equip": [
        [kenney("drawKnife3.ogg", pitch=0.75), kenney("beltHandle1.ogg", pitch=0.85, gain=0.5, delay=0.08)],
        [kenney("drawKnife1.ogg", pitch=0.75), kenney("beltHandle2.ogg", pitch=0.85, gain=0.5, delay=0.08)],
    ],
    "equipment/shield_equip": [
        [kenney("handleSmallLeather.ogg"), kenney("chop.ogg", pitch=0.6, gain=0.35, delay=0.12)],
        [kenney("handleSmallLeather2.ogg"), kenney("chop.ogg", pitch=0.55, gain=0.35, delay=0.1)],
    ],
    "equipment/armor_equip": [
        [kenney("cloth3.ogg"), kenney("metalLatch.ogg", pitch=0.8, gain=0.45, delay=0.1)],
        [kenney("cloth2.ogg"), kenney("metalClick.ogg", pitch=0.75, gain=0.45, delay=0.08)],
        [kenney("handleSmallLeather2.ogg"), kenney("metalLatch.ogg", pitch=0.7, gain=0.4, delay=0.06)],
    ],
    "equipment/cloth_equip": [
        [kenney("cloth1.ogg"), kenney("clothBelt.ogg", gain=0.5, delay=0.1)],
        [kenney("cloth4.ogg"), kenney("clothBelt2.ogg", gain=0.5, delay=0.1)],
    ],
}

BLADE_DROP_STARTS = [0.45, 2.78]
DROP_SOUNDS = {
    "equipment/short_sword_drop": [[layer(BLADE_DROPS, start, 1.2, pitch=1.1)] for start in BLADE_DROP_STARTS],
    "equipment/great_sword_drop": [[layer(BLADE_DROPS, start, 1.4, pitch=0.8)] for start in BLADE_DROP_STARTS],
    "equipment/shield_drop": [
        [layer(PLANKS_CLATTERING, 1.55, 1.0, pitch=0.85), kenney("dropLeather.ogg", pitch=0.8, gain=0.5)],
        [layer(PLANKS_CLATTERING, 4.5, 0.8, pitch=0.8), kenney("dropLeather.ogg", pitch=0.75, gain=0.5)],
    ],
    "equipment/armor_drop": [
        [kenney("dropLeather.ogg"), kenney("metalClick.ogg", pitch=0.7, gain=0.5, delay=0.03)],
        [kenney("dropLeather.ogg", pitch=0.9), kenney("metalLatch.ogg", pitch=0.7, gain=0.45, delay=0.04)],
    ],
    "equipment/cloth_drop": [
        [kenney("dropLeather.ogg", pitch=1.1), kenney("cloth2.ogg", gain=0.4)],
        [kenney("dropLeather.ogg", pitch=1.05), kenney("cloth4.ogg", gain=0.4)],
    ],
}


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
STONE_ROOM_SOUNDS = {
    "footsteps/boot_stone_step",
    "footsteps/barefoot_stone_step",
    "hero/hurt",
    "hero/bitten",
    "hero/death",
    "weapons/short_sword_body_hit",
    "weapons/great_sword_body_hit",
    "weapons/short_sword_shield_hit",
    "weapons/great_sword_shield_hit",
}
EQUALIZED_SOUNDS = {}
HIGH_PASSED_SOUNDS = {
    "footsteps/barefoot_dirt_step": 450.0,
}
LOUDNESS_MATCHED_SOUNDS = {
    "footsteps/boot_dirt_step": -22.0,
    "footsteps/barefoot_dirt_step": -29.5,
    "footsteps/boot_water_step": -22.5,
    "footsteps/barefoot_water_step": -27.5,
    "ambience/pebbles": -30.0,
    "ambience/crow": -28.0,
    "ambience/wood_creak": -30.0,
    "ambience/ember_pop": -28.0,
    "ambience/bellows_puff": -28.0,
    "ambience/anvil_strike": -22.0,
    "ambience/alembic_bubble": -26.0,
    "ambience/glass_clink": -26.0,
    "ambience/parchment_rustle": -32.0,
    "ambience/parchment_shuffle": -30.0,
    "ambience/canvas_flap": -30.0,
    "ambience/infirmary_cough": -28.0,
    "ambience/wind_gust": -28.0,
    "hero/hurt": -20.0,
    "creatures/deserter_hurt": -20.0,
    "weapons/short_sword_body_hit": -17.0,
    "weapons/great_sword_body_hit": -17.0,
    "weapons/short_sword_shield_hit": -17.0,
    "weapons/great_sword_shield_hit": -16.0,
    **{prefix: -24.0 for prefix in EQUIP_SOUNDS},
    **{prefix: -22.0 for prefix in DROP_SOUNDS},
}

SOUNDS = {
    "footsteps/boot_stone_step": single_hits(BOOT_STONE_TAKES, 0.25),
    "footsteps/barefoot_stone_step": single_hits(BAREFOOT_STONE_TAKES, 0.2),
    "footsteps/barefoot_wood_step": single_hits([(WOOD, start) for start in [3.186, 43.701, 19.82, 28.414, 35.419]], 0.25),
    "footsteps/boot_dirt_step": boot_dirt_steps(),
    "footsteps/barefoot_dirt_step": barefoot_dirt_steps(),
    "footsteps/boot_water_step": boot_water_steps(),
    "footsteps/barefoot_water_step": barefoot_water_steps(),
    "creatures/lurker_crawl_step": crawl_pads(),
    "creatures/lurker_dash_step": dash_strides(),
    "creatures/lurker_reveal": [[layer(LURKER_REVEAL_CAPTURE, 0.15, 4.0)]],
    "ambience/drip": single_hits([(CAVE_DRIPS, start) for start in [1.39, 5.84, 20.14, 25.15, 34.88, 56.74]], 2.5),
    "ambience/pebbles": [
        [layer(GRAVEL_DEBRIS, 0.04, 4.4)],
        [layer(STONE_CRUMBLE, 0.19, 3.7)],
        [layer(STONES_FALLING, 0.32, 3.8, pitch=0.8)],
    ],
    "ambience/crow": [
        [layer(CROW_RAVEN, 0.02, 1.25, pitch=0.95)],
        [layer(CROW_CAW, 0.02, 0.58, pitch=0.92)],
    ],
    "ambience/wood_creak": [
        [layer(WOOD_CREAK_SHORT, 0.02, 0.95, pitch=0.88)],
        [layer(WOOD_CREAK_LONG, 0.95, 0.85, pitch=0.90)],
    ],
    "ambience/ember_pop": [
        [layer(MAPLE_FIRE, 5.4, 0.55, pitch=0.95)],
        [layer(MAPLE_FIRE, 15.2, 0.55, pitch=0.90)],
    ],
    "ambience/bellows_puff": [
        [layer(BELLOWS_PUFF, 0.25, 1.6, pitch=0.92, fade_in=0.08)],
        [layer(BELLOWS_PUFF, 3.25, 1.6, pitch=0.88, fade_in=0.08)],
    ],
    "ambience/anvil_strike": [
        [layer(ANVIL_STRIKE, 0.312, 0.98, pitch=1.00)],
        [layer(ANVIL_STRIKE, 0.312, 0.98, pitch=0.98)],
        [layer(ANVIL_STRIKE, 0.312, 0.98, pitch=1.02)],
    ],
    "ambience/alembic_bubble": [
        [
            layer(ALEMBIC_BUBBLING, 0.10, 0.90, pitch=0.62, fade_in=0.22),
            layer(ALEMBIC_BUBBLING, 1.65, 0.90, pitch=0.62, delay=1.05, fade_in=0.22),
        ],
        [
            layer(ALEMBIC_BUBBLING, 1.65, 0.90, pitch=0.58, fade_in=0.22),
            layer(ALEMBIC_BUBBLING, 0.10, 0.90, pitch=0.58, delay=1.10, fade_in=0.22),
        ],
    ],
    "ambience/glass_clink": [
        [layer(GLASS_CLINK, 1.95, 0.7, pitch=1.10)],
        [layer(GLASS_CLINK, 8.65, 2.0, pitch=1.08, fade_in=0.04)],
        [layer(GLASS_CLINK, 12.40, 1.7, pitch=1.05, fade_in=0.04)],
        [layer(GLASS_CLINK, 16.90, 1.6, pitch=1.12, fade_in=0.04)],
    ],
    "ambience/parchment_rustle": [
        [layer(PARCHMENT, 2.0, 1.2, fade_in=0.15)],
        [layer(PARCHMENT, 24.0, 1.2, fade_in=0.15)],
    ],
    "ambience/parchment_shuffle": [
        [layer(PARCHMENT, 52.3, 2.4, pitch=0.95, fade_in=0.12)],
        [
            layer(PARCHMENT, 37.3, 2.2, pitch=0.92, fade_in=0.12),
            layer(PARCHMENT, 54.4, 1.4, pitch=1.02, gain=0.7, delay=0.75, fade_in=0.10),
        ],
    ],
    "ambience/canvas_flap": [
        [layer(CANVAS_FLAP, 4.2, 1.8, pitch=0.92, fade_in=0.15)],
        [layer(CANVAS_FLAP, 13.0, 1.8, pitch=0.88, fade_in=0.15)],
    ],
    "ambience/infirmary_cough": [
        [layer(INFIRMARY_COUGH, 0.20, 0.90, pitch=0.94, fade_in=0.04)],
        [layer(INFIRMARY_COUGH, 7.95, 1.65, pitch=0.92, fade_in=0.04)],
        [layer(INFIRMARY_COUGH, 18.70, 1.95, pitch=0.96, fade_in=0.04)],
    ],
    "ambience/wind_gust": [
        [layer(POLAR_WIND, 3.0, 3.8, fade_in=0.6)],
        [layer(POLAR_WIND, 38.0, 4.0, fade_in=0.7)],
    ],
    "hero/panting": [[layer(PANTING, 0.15, 5.0)]],
    "hero/hurt": single_hits([(PAIN_GRUNTS, start) for start in [4.9, 7.1, 19.25, 21.8]], 0.4),
    "hero/bitten": [[layer(PAIN_GRUNTS, 12.6, 1.2)], [layer(PAIN_GRUNTS, 16.15, 1.25)]],
    "hero/death": [[layer(MALE_DEATH, 0.5, 1.15, pitch=0.95)]],
    "creatures/deserter_panting": [[layer(PANTING, 5.85, 2.4, pitch=0.8)]],
    "creatures/deserter_scream": [[layer(DEMON_SCREAM, 0.07, 2.1, pitch=0.9)]],
    "creatures/deserter_lunge": [[layer(DEMON_SCREAM, 0.14, 0.62, pitch=0.96)]],
    "creatures/deserter_bite_growl": [[layer(MONSTER_BITE, 0.38, 1.4, pitch=0.9)]],
    "creatures/deserter_bite": [[layer(FLESH_BITES, 9.27, 0.7, pitch=0.9)]],
    "creatures/deserter_hurt": [[layer(MALE_GRUNTS, start, 0.75, pitch=0.8)] for start in [0.25, 3.6, 6.95]],
    "creatures/deserter_death": [
        [layer(ZOMBIE_DEATH, 0.04, 0.6, pitch=0.85), layer(DYING_MONSTER, 1.6, 3.0, pitch=0.85, gain=0.55, delay=0.35)],
    ],
    "weapons/short_sword_body_hit": short_sword_body_hits(),
    "weapons/great_sword_body_hit": great_sword_body_hits(),
    "weapons/short_sword_shield_hit": short_sword_shield_hits(),
    "weapons/great_sword_shield_hit": great_sword_shield_hits(),
    **EQUIP_SOUNDS,
    **DROP_SOUNDS,
    "weapons/deserter_weapons_drop": [
        [layer(BLADE_DROPS, 2.78, 1.2), layer(PLANKS_CLATTERING, 1.55, 1.0, pitch=0.85, gain=0.6, delay=0.07)],
    ],
}


def loop_layer(source, start, gain=1.0):
    return {"source": source, "start": start, "gain": gain}


LOOPS = {
    "ambience/dungeon_air_loop": {
        "layers": [loop_layer(DUNGEON_AIR, 2.0), loop_layer(WIND_DRONE, 8.0, gain=0.35)],
        "length": 48.0,
        "crossfade": 4.0,
    },
    "ambience/torch_loop": {
        "layers": [loop_layer(MAPLE_FIRE, 24.0)],
        "length": 30.0,
        "crossfade": 3.0,
    },
    "ambience/refuge_wind_loop": {
        "layers": [loop_layer(OPEN_PLAIN_WIND, 1.0)],
        "length": 34.0,
        "crossfade": 4.0,
    },
    "ambience/bonfire_loop": {
        "layers": [loop_layer(MAPLE_FIRE, 2.0)],
        "length": 12.0,
        "crossfade": 2.0,
    },
    "ambience/forge_hearth_loop": {
        "layers": [loop_layer(MAPLE_FIRE, 10.0)],
        "length": 20.0,
        "crossfade": 3.0,
        "lowpass_hz": 850.0,
    },
    "ambience/alembic_loop": {
        "layers": [loop_layer(ALEMBIC_BUBBLING, 0.1)],
        "length": 2.5,
        "crossfade": 0.5,
    },
    "ambience/cauldron_loop": {
        "layers": [loop_layer(ALEMBIC_BUBBLING, 0.1)],
        "length": 2.5,
        "crossfade": 0.5,
        "lowpass_hz": 700.0,
    },
}


def decode(ffmpeg, name):
    command = [ffmpeg, "-v", "error", "-i", str((SOURCES / name).resolve()), "-ac", "1", "-ar", str(SAMPLE_RATE)]
    if name in SOURCE_FILTERS:
        command += ["-af", SOURCE_FILTERS[name]]
    command += ["-f", "f32le", "-"]
    return np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, dtype=np.float32)


def render_layer(audio, spec):
    first = int((spec["start"] - PRE_ROLL) * SAMPLE_RATE)
    piece = audio[first:first + int(spec["length"] * SAMPLE_RATE)].astype(np.float64)
    count = int(len(piece) / spec["pitch"])
    piece = np.interp(np.arange(count) * spec["pitch"], np.arange(len(piece)), piece)
    fade_in = int(spec["fade_in"] * SAMPLE_RATE)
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


def low_pass(signal, cutoff_hz):
    coefficient = np.exp(-2.0 * np.pi * cutoff_hz / SAMPLE_RATE)
    filtered = np.zeros_like(signal)
    previous = 0.0
    for index, sample in enumerate(signal):
        previous = (1.0 - coefficient) * sample + coefficient * previous
        filtered[index] = previous
    return filtered


def render_loop(loop, sources):
    length = int(loop["length"] * SAMPLE_RATE)
    crossfade = int(loop["crossfade"] * SAMPLE_RATE)
    mix = np.zeros(length + crossfade)
    for spec in loop["layers"]:
        first = int(spec["start"] * SAMPLE_RATE)
        piece = sources[spec["source"]][first:first + length + crossfade].astype(np.float64)
        mix += piece / np.sqrt(np.mean(piece * piece)) * spec["gain"]
    ramp = np.linspace(0.0, np.pi / 2.0, crossfade)
    looped = mix[:length].copy()
    looped[:crossfade] = mix[:crossfade] * np.sin(ramp) + mix[length:] * np.cos(ramp)
    if "lowpass_hz" in loop:
        looped = low_pass(looped, loop["lowpass_hz"])
    looped *= 10.0 ** (LOOP_LOUDNESS_DBFS / 20.0) / np.sqrt(np.mean(looped * looped))
    peak_limit = 10.0 ** (PEAK_DBFS / 20.0)
    return np.clip(looped, -peak_limit, peak_limit)


def high_pass(signal, cutoff_hz):
    alpha = 1.0 / (1.0 + 2.0 * np.pi * cutoff_hz / SAMPLE_RATE)
    filtered = np.zeros_like(signal)
    previous_input = 0.0
    previous_output = 0.0
    for index, sample in enumerate(signal):
        previous_output = alpha * (previous_output + sample - previous_input)
        previous_input = sample
        filtered[index] = previous_output
    return filtered


def equalized(ffmpeg, signal, chain):
    command = [ffmpeg, "-v", "error", "-f", "f32le", "-ar", str(SAMPLE_RATE), "-ac", "1", "-i", "-",
               "-af", chain, "-f", "f32le", "-"]
    output = subprocess.run(command, input=signal.astype(np.float32).tobytes(), capture_output=True, check=True)
    return np.frombuffer(output.stdout, dtype=np.float32).astype(np.float64)


def at_loudness(signal, loudness_dbfs):
    loudness_gain = 10.0 ** (loudness_dbfs / 20.0) / np.sqrt(np.mean(signal * signal))
    peak_gain = 10.0 ** (PEAK_DBFS / 20.0) / np.max(np.abs(signal))
    return signal * min(loudness_gain, peak_gain)


def encode(ffmpeg, signal, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    command = [ffmpeg, "-v", "error", "-y", "-f", "f32le", "-ar", str(SAMPLE_RATE), "-ac", "1", "-i", "-",
               "-c:a", "libvorbis", "-q:a", "6", str(path)]
    subprocess.run(command, input=signal.astype(np.float32).tobytes(), check=True)


def main():
    args = sys.argv[1:]
    only = set(args[args.index("--only") + 1:]) if "--only" in args else None
    if only is not None:
        args = args[: args.index("--only")]
    output_dir = Path(args[0]).resolve()
    ffmpeg = args[1] if len(args) > 1 else shutil.which("ffmpeg")
    if ffmpeg is None:
        sys.exit("ffmpeg not found: pass its path as the second argument")
    sounds = {prefix: variants for prefix, variants in SOUNDS.items() if only is None or prefix in only}
    loops = {name: loop for name, loop in LOOPS.items() if only is None or name in only}
    names = {spec["source"] for variants in sounds.values() for layers in variants for spec in layers}
    names |= {spec["source"] for loop in loops.values() for spec in loop["layers"]}
    sources = {name: decode(ffmpeg, name) for name in names}
    for prefix, variants in sounds.items():
        for index, layers in enumerate(variants):
            path = output_dir / f"{prefix}_{index}.ogg"
            signal = render(layers, sources)
            if prefix in STONE_ROOM_SOUNDS:
                signal = in_stone_room(signal)
            if prefix in EQUALIZED_SOUNDS:
                signal = equalized(ffmpeg, signal, EQUALIZED_SOUNDS[prefix])
            if prefix in HIGH_PASSED_SOUNDS:
                signal = high_pass(signal, HIGH_PASSED_SOUNDS[prefix])
            if prefix in LOUDNESS_MATCHED_SOUNDS:
                signal = at_loudness(signal, LOUDNESS_MATCHED_SOUNDS[prefix])
            encode(ffmpeg, signal, path)
            print(f"EXPORTED {path}")
    for name, loop in loops.items():
        path = output_dir / f"{name}.ogg"
        encode(ffmpeg, render_loop(loop, sources), path)
        print(f"EXPORTED {path}")


main()
