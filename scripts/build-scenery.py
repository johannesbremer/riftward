"""Bake mirrored arena terrain, routes and landmarks. Run from the repository root after import-worlds.py."""

import random
import struct
from math import ceil, cos, dist, hypot, pi, radians, sin, sqrt
from pathlib import Path

MAP = Path("crates/arena/src/map")
(
    AIR,
    BASALT,
    STONE,
    TURF,
    SOIL,
    TILE,
    BEAM,
    COPPER,
    PLANK,
    TIDE,
    FLARE,
    WATER,
    BARK,
    LEAF,
    BLOOM,
    LAMP,
) = range(16)
IRON, GLASS, MARBLE, SLATE, PATINA, CEDAR, FLUTED, BRICK = range(24, 32)
blocks = {}
ground = {}


def load_ground():
    """Find planting heights on Highlands before placing the cherry trees."""
    cursor = 0
    for (run,) in struct.iter_unpack("<H", (MAP / "highlands.rle").read_bytes()):
        end = cursor + (run >> 5) + 1
        if run & 31 in (BASALT, STONE, TURF, SOIL, MARBLE, IRON, SLATE, COPPER, PLANK, CEDAR):
            for i in range(cursor, end):
                y, row = divmod(i, 304 * 128)
                if y < 60:
                    z, x = divmod(row, 304)
                    ground[x - 152, z - 64] = y
        cursor = end


def top(x, z):
    return ground.get((x, z), 0) if ground else 8


def put(x, y, z, block):
    blocks[round(x), round(y), round(z)] = block


def box(x, y, z, a, h, c, b):
    for i in range(round(x - a), round(x + a) + 1):
        for j in range(round(z - c), round(z + c) + 1):
            for t in range(int(y), int(y + h)):
                put(i, t, j, b)


def line(a, b, t, rad=0):
    n = max(1, int(dist(a, b) * 2))
    for i in range(n + 1):
        x, y, z = [round(c + (d - c) * i / n) for c, d in zip(a, b)]
        box(x, y - rad, z, rad, 1 + 2 * rad, rad, t)


def disk(x, y, z, r, b, inner=-1):
    for i in range(-ceil(r), ceil(r) + 1):
        for j in range(-ceil(r), ceil(r) + 1):
            if inner < hypot(i, j) <= r:
                put(x + i, y, z + j, b)


def ball(x, y, z, a, h, c, b):
    for i in range(-a, a + 1):
        for j in range(-c, c + 1):
            for t in range(-h, h + 1):
                if (i / a) ** 2 + (j / c) ** 2 + (t / h) ** 2 <= 1.05:
                    put(x + i, y + t, z + j, b)


def tower(x, y, z, r, h, b):
    for i in range(h):
        disk(x, y + i, z, r, b, r - 1.6)


def spire(x, y, z, r, h, b):
    for i in range(h):
        disk(x, y + i, z, max(0.5, r * (1 - i / h) ** 1.4), b)


def roof(x, y, z, r, b):
    for a in range(-r, r + 1):
        for c in range(-r, r + 1):
            d = max(abs(a), abs(c))
            h = round(
                (r - d) ** 1.5 / 5 + max(0, (min(abs(a), abs(c)) - r * 0.65) * 0.75)
            )
            put(x + a, y + h, z + c, b)
            if d == r:
                put(x + a, y + h - 1, z + c, BEAM)


def pagoda(x, y, z, r, n):
    for i in range(n):
        a = r - i
        bay = a - 3
        box(x, y, z, bay, 1, bay, CEDAR)
        box(x, y + 1, z, bay, 3, bay, GLASS)
        box(x, y + 1, z, bay - 1, 3, bay - 1, AIR)
        box(x, y + 1, z, 0, 3, 0, LAMP)
        for u in (-1, 1):
            for j in range(-a + 3, a - 2, 3):
                box(x + j, y, z + u * (a - 2), 0, 5, 0, COPPER)
                box(x + u * (a - 2), y, z + j, 0, 5, 0, COPPER)
        box(x, y + 4, z, a - 2, 1, a - 2, BEAM)
        roof(x, y + 6, z, a, SLATE)
        y += 7
    box(x, y, z, 0, 6, 0, COPPER)
    put(x, y + 6, z, LAMP)


def tree(x, z, h, snow=False):
    y = top(x, z)
    if y < 3:
        return
    box(x, y, z, 0, h, 0, BARK)
    if snow:
        for t in range(3, h + 2):
            r = (h + 2 - t) * 0.32 + (t % 3) * 0.43
            disk(x, y + t, z, r, LEAF)
            if t % 3 == 2 or t >= h:
                disk(x, y + t + 1, z, r, TURF)
    else:
        for u, v in [(3, 1), (-4, -1), (0, 3), (1, -3), (0, 0)]:
            t = y + h + random.randint(-2, 2) + (2 if u == v else 0)
            line((x, y + h // 2, z), (x + u, t, z + v), BARK)
            ball(x + u, t, z + v, 4, 2, 4, random.choice([LEAF, BLOOM, BLOOM]))


def gate(x, y, z, r):
    for u in [-1, 1]:
        box(x, y, z + u * r, 1, 14, 1, COPPER)
        box(x, y, z + u * r, 1, 3, 1, PLANK)
        box(x, y + 10, z + u * (r + 2), 0, 2, 0, LAMP)
    box(x, y + 10, z, 0, 1, r + 3, COPPER)
    box(x, y + 13, z, 1, 2, r + 4, BEAM)
    box(x, y + 15, z, 1, 1, r + 5, PLANK)
    for u in [-1, 1]:
        box(x, y + 16, z + u * (r + 5), 1, 1, 1, PLANK)


def hoop(x, y, z, r, tilt, twist, b, w=1):
    for j in range(500):
        a = j * pi / 250
        u = r * cos(a)
        v = r * sin(a) * cos(tilt)
        px = x + u * cos(twist) - v * sin(twist)
        pz = z + u * sin(twist) + v * cos(twist)
        box(px, y + r * sin(a) * sin(tilt) - w, pz, w, 1 + w * 2, w, b)


def post(x, z, y, h, b, r=2):
    tower(x, y, z, r, h, b)
    for j in (0, 1, h - 2, h - 1):
        disk(x, y + j, z, r + 1, TILE if j % 2 else COPPER)


def turrets():
    return [(91, -84, 7), (91, 84, 7), (175, 0, 16)]


def temple(x, y, z):
    # Leave the outer rim of the island visible around the marble court.
    box(x, y + 1, z, 8, 25, 8, AIR)
    disk(x, y, z, 12.5, MARBLE)
    # Two-block shafts leave a three-block aisle on each flag approach.
    for i in (-7, -3, 2, 6):
        for j in (-7, -3, 2, 6):
            if i in (-3, 2) and j in (-3, 2):
                continue
            for u in (i, i + 1):
                for v in (j, j + 1):
                    put(x + u, y + 1, z + v, PATINA)
                    box(x + u, y + 2, z + v, 0, 7, 0, FLUTED)
                    put(x + u, y + 9, z + v, COPPER)

    # Face each pediment toward the road, with a single block of overhang.
    box(x, y + 10, z, 8, 1, 8, MARBLE)
    for i in range(-8, 9):
        rise = (8 - abs(i)) // 3
        for j in range(-8, 9):
            u, v = (j, i) if z == 0 else (i, j)
            if abs(j) == 7:
                box(x + u, y + 11, z + v, 0, rise, 0, MARBLE)
            put(x + u, y + 11 + rise, z + v, PATINA)


def sun(x, y, z, r):
    hoop(x, y, z, r, pi / 2, pi / 2, COPPER, 0)
    ball(x, y, z, 2, r - 2, r - 2, LAMP)
    for j in range(12):
        a = j * pi / 6
        for t in range(r + 1, r + 3 + (j % 3 == 0)):
            put(x, y + t * sin(a), z + t * cos(a), COPPER)


def orb(x, y, z, r):
    for a, b, c in [(1.2, 0.9, COPPER), (-1.1, 1.3, TILE), (0.18, 0, COPPER)]:
        hoop(x, y, z, r, a, b, c)
    ball(x, y, z, r // 2, r // 2, r // 2, BLOOM)
    hoop(x, y, z, r * 0.65, -0.35, 0, LAMP, 0)


# Directional IDs follow the importer's material table. The other bank rotates 180 degrees.
EAST, WEST, SOUTH, NORTH = range(16, 20)


def floor(x1, x2, y, z1, z2, b):
    for x in range(x1, x2 + 1):
        for z in range(z1, z2 + 1):
            put(x, y, z, b)


def flight(x, y, z, direction, rise, width=1):
    """Start on the low landing. Clear three blocks over each tread."""
    dx, dz = [(1, 0), (-1, 0), (0, 1), (0, -1)][direction - EAST]
    for i in range(rise + 1):
        for w in range(-width, width + 1):
            a, c = x + dx * i + dz * w, z + dz * i + dx * w
            put(a, y + i - 1, c, BEAM)
            put(a, y + i, c, direction if i else PLANK)
            box(a, y + i + 1, c, 0, 3, 0, AIR)


def ladder(x, y, z, end):
    for h in range(y + 1, end + 1):
        put(x + 1, h, z, BEAM)
        put(x, h, z, 20)
    box(x + 1, end + 1, z, 0, 3, 0, AIR)
    box(x, end + 1, z, 0, 3, 0, AIR)


def sunvault():
    # A stepped sun temple straddles the spawn. The top terrace overlooks both flanks.
    sun(43, 26, 0, 6)
    for i in range(10):
        for s in [-1, 1]:
            z = s * (16 - i)
            floor(31 + i, 45, 9 + i, z, z, TILE if i % 3 else COPPER)
            for x in range(31 + i, 46):
                box(x, 7, z, 0, 2 + i, 0, STONE)
        floor(40 + i // 2, 45, 9 + i, -6, 6, TILE)
    box(41, 9, 0, 2, 6, 6, AIR)
    floor(38, 45, 18, -8, 8, COPPER)
    for s in [-1, 1]:
        box(43, 18, s * 7, 1, 11, 1, TILE)
        for h in [19, 25, 29]:
            box(43, h, s * 7, 2, 1, 2, COPPER)
        spire(43, 30, s * 7, 2, 4, LAMP)
        floor(20, 33, 14, s * 10 - 2, s * 10 + 2, TILE)
        for x in [21, 26, 32]:
            box(x, 8, s * 12, 1, 7, 0, STONE)
            box(x, 15, s * 12, 1, 1, 0, COPPER)
        floor(32, 39, 14, s * 10 - 1, s * 10 + 1, PLANK)
        flight(37, 8, s * 10, WEST, 6)
        floor(36, 38, 8, min(s * 10, 0), max(s * 10, 0), TILE)
        box(37, 9, s * 9, 0, 3, 2, AIR)
        flight(33, 14, s * 8, EAST, 4)
        floor(38, 40, 18, s * 8 - 1, s * 8 + 1, TILE)
        ladder(25, 8, s * 11, 14)
    # A staircase on the crown gives a second way up besides the spring.
    flight(7, 8, 4, WEST, 6, 0)

    # Sun gate: a stepped crown over the eastern terrace.
    for i in range(5):
        box(23, 14 + i, 10, 3, 1, 3 if i in (0, 4) else 2, COPPER if i % 2 == 0 else TILE)
    for z in [7, 13]:
        box(24, 15, z, 0, 7, 0, TILE)
        box(24, 21, z, 1, 1, 1, COPPER)
        spire(24, 22, z, 1, 3, LAMP)
    flight(30, 14, 10, WEST, 4)


def canvas(z, top_y, width, drop, skull=False):
    """Billow a square sail forward from the yard, with a reefed lower edge."""
    box(23, top_y, z, width + 1, 1, 0, BARK)
    emblem = [
        "...#####...",
        "..#######..",
        ".#########.",
        ".##..#..##.",
        ".##..#..##.",
        "..###.###..",
        "...#####...",
        "...#.#.#...",
        "#.........#",
        ".###...###.",
        "....###....",
        ".###...###.",
        "#.........#",
    ]
    for u in range(-width, width + 1):
        for j in range(drop - abs(u) // 5):
            bulge = round(3 * sin(pi * (j + 1) / drop) * (1 - 0.45 * (u / width) ** 2))
            cloth = BEAM if skull else TILE
            if abs(u) == width or j in (0, drop - 1):
                cloth = FLARE
            elif (
                skull
                and abs(u) <= 5
                and 1 <= j <= len(emblem)
                and emblem[j - 1][u + 5] == "#"
            ):
                cloth = TILE
            elif not skull and abs(u) == width - 2:
                cloth = COPPER
            put(23 + u, top_y - j - 1, z + bulge, cloth)


def breakwater():
    # The second galleon is rotated around the channel. The waist and inner rows
    # of gunports face the other ship, while each bow projects past its stern.
    for z in range(-31, 54):
        width = min(14, 9 + (z + 31) // 2, 1 + round(13 * sqrt((53 - z) / 23)))
        for y in range(1, 10):
            radius = max(0, width - [0, 10, 7, 5, 3, 1, 0, 0, 0, 0][y])
            trim = [AIR, BEAM, BEAM, BARK, BEAM, COPPER, BARK, BARK, COPPER, BEAM][y]
            for u in range(-radius, radius + 1):
                if abs(u) == radius or y in (5, 8):
                    b = trim if abs(u) == radius else (BARK if u % 6 == 0 else PLANK)
                    put(23 + u, y, z, b)
        for side in (-1, 1):
            x = 23 + side * width
            if z % 5 == 0:
                put(x, 10, z, COPPER)
                if z % 10 == 0:
                    put(x, 11, z, LAMP)
            if z % 6 == 0:
                box(x - side * 5, 6, z, 0, 2, 0, BARK)
    # Captain's cabin with lit stern windows and stairs to the quarterdeck.
    for z in range(-31, -18):
        w = min(13, 9 + (z + 31) // 2)
        floor(23 - w, 23 + w, 14, z, z, PLANK)
        for u in range(-w, w + 1):
            if z in (-31, -19) or abs(u) == w:
                box(23 + u, 9, z, 0, 5, 0, BARK)
                box(23 + u, 14, z, 0, 2, 0, COPPER)
                if (u + z) % 3 and z != -19:
                    box(23 + u, 11, z, 0, 2, 0, LAMP)
    box(23, 9, -19, 2, 4, 0, AIR)
    floor(14, 32, 14, -33, -31, COPPER)
    for s in [-1, 1]:
        flight(23 + s * 8, 8, -12, NORTH, 6)
        floor(14, 32, 14, -19, -19, PLANK)
        box(23 + s * 8, 15, -19, 1, 2, 0, AIR)
        # Descend between the two batteries into the enclosed gun deck.
        flight(23 + s * 7, 5, 15, SOUTH, 3)
        floor(23 + s * 7 - 1, 23 + s * 7 + 1, 8, 19, 19, PLANK)
        # Boarding planks, with clear lanes between gun carriages.
        floor(5, 11, 8, s * 12 - 1, s * 12 + 1, PLANK)
        box(9, 9, s * 12, 0, 3, 1, AIR)
        box(23 + s * 9, 15, -29, 0, 4, 0, BEAM)
        put(23 + s * 9, 19, -29, LAMP)
    floor(4, 11, 8, -1, 1, PLANK)
    box(9, 9, 0, 0, 3, 1, AIR)
    # Raised forecastle and projecting bowsprit.
    for z in range(36, 54):
        w = min(12, 1 + round(12 * sqrt((53 - z) / 17)))
        floor(23 - w, 23 + w, 12, z, z, PLANK)
        for s in [-1, 1]:
            box(23 + s * w, 9, z, 0, 5, 0, BEAM)
            put(23 + s * w, 13, z, COPPER)
    for x in (17, 29):
        flight(x, 8, 31, SOUTH, 4)
    line((23, 12, 43), (23, 18, 62), BARK, 1)
    line((23, 35, 28), (23, 19, 62), BEAM)
    for j in range(21):
        box(23, 18, 34 + j, 0, 18 - j * 4 // 5, 0, FLARE if j % 7 == 0 else TILE)
    # Three masts, accessible fighting tops, pennants and shrouds.
    for z, h, base in [(-24, 34, 14), (7, 48, 8), (28, 37, 8)]:
        box(23, base, z, 0, h - base, 0, BARK)
        disk(23, h - 5, z, 3, BARK)
        disk(23, h - 4, z, 3, COPPER, 2)
        for j in range(1, 10):
            box(23, h - 3 + j // 6, z - j, 0, 4 - (j > 6), 0, FLARE)
        for s in [-1, 1]:
            line((23, h - 5, z), (23 + s * 11, base + 1, z - 4), BARK)
            line((23, h - 5, z), (23 + s * 11, base + 1, z + 4), BARK)
        if z == 7:
            canvas(z, 42, 10, 9)
            canvas(z, 31, 13, 16, True)
        elif z == 28:
            canvas(z, 31, 10, 8)
            canvas(z, 22, 11, 8)
        else:
            canvas(z, 28, 8, 9)
    line((23, 34, -24), (23, 47, 7), BARK)
    line((23, 47, 7), (23, 36, 28), BARK)
    # Open a hatch beside each mast through the canvas.
    for z, h, base in [(-24, 34, 14), (7, 48, 8), (28, 37, 8)]:
        ladder(22, base, z, h - 5)
    for x in (18, 28):
        box(x, 9, -7, 0, 4, 0, BARK)
        box(x, 9, 9, 0, 4, 0, BARK)
        box(x, 12, 1, 0, 1, 8, FLARE)
        put(x, 13, -7, LAMP)


def crags():
    # Tapered root islands. A shallow ravine separates the trees from the flag.
    for x in range(20, 86):
        for z in range(-28, 29):
            d = min(
                hypot(x - 60, z) - 24,
                hypot(x - 32, z) - 17,
                hypot(x - 33, z - 18) - 10,
                hypot(x - 43, z + 18) - 11,
            )
            if d > 0 and not (x <= 60 and abs(z) <= 12):
                continue
            y = 4 if 12 < abs(z) < 16 and x < 58 else 8
            for h in range(min(y, max(1, round(5 + min(0, d) * 0.45))), y + 1):
                put(x, h, z, TURF if h == y else SOIL if h > y - 3 else STONE)
    for x, z, h, r in [
        (64, 0, 36, 7),
        (33, 18, 25, 4),
        (43, -18, 28, 5),
        (67, 15, 20, 3),
        (58, -16, 24, 4),
    ]:
        for i in range(h):
            disk(x, 8 + i, z, r + max(0, 5 - i) * 0.6, BARK, r - 2)
        for j in range(7):
            a = 2 * pi * j / 7
            u, v = round(x + cos(a) * (r + 3)), round(z + sin(a) * (r + 3))
            y = 8 + h - 4 + j % 3 * 3
            line((x, 8 + h // 2, z), (u, y, v), BARK, 1)
            ball(u, y, v, r + 1, 2, r + 1, LEAF if j % 3 else BLOOM)
        disk(x, 8 + h + 3, z, r + 3, LEAF)
        box(x, 9, z, r + 3, 5, 1, AIR)
        box(x, 9, z, 1, 5, r + 3, AIR)
        disk(x, 19, z, r + 3, PLANK)
        for j in range(0, 360, 45):
            put(
                x + round((r + 2) * cos(radians(j))),
                20,
                z + round((r + 2) * sin(radians(j))),
                LAMP,
            )
        box(x, 20, z, r + 1, 4, 1, AIR)
        box(x, 20, z, 1, 4, r + 1, AIR)
        ladder(x - 2, 8, z + 1, 19)
    for s in [-1, 1]:
        for x in [28, 48, 54]:
            floor(x - 1, x + 1, 8, min(11 * s, 19 * s), max(11 * s, 19 * s), PLANK)
        floor(27 if s > 0 else 37, 65, 19, s * 18 - 1, s * 18 + 1, PLANK)
        for i in range(12):
            floor(62, 65, 19, s * (i + 7), s * (i + 7), PLANK)
        for x in range(39, 63, 5):
            box(x, 19, s * 20, 0, 3, 0, BEAM)
            line((x, 21, s * 20), (x + 3, 20, s * 20), COPPER)
            line((x + 3, 20, s * 20), (x + 5, 21, s * 20), COPPER)
        flight(54, 8, 18 * s, WEST, 11)
        flight(48, 4, 14 * s, NORTH if s == 1 else SOUTH, 4)
    floor(23, 31, 19, 16, 20, PLANK)
    floor(26, 30, 8, 15, 20, TURF)
    ladder(27, 8, 19, 19)
    # The flag sits beneath a treehouse with openings for drop attacks.
    for z in [-5, 5]:
        for x in [33, 39]:
            box(x, 9, z, 0, 6, 0, BARK)
        floor(32, 40, 14, z - 2, z + 2, PLANK)
        ladder(37, 8, z, 14)
        box(35, 15, z, 2, 1, 0, FLARE)

    # Open a firing gallery through the trunk, keeping the canopy overhead.
    box(32, 20, 18, 8, 5, 2, AIR)
    for z in (16, 20):
        box(27, 19, z, 0, 3, 0, BARK)
        put(27, 22, z, LAMP)


def fjord():
    # A hydroelectric dam with a spillway, two maintenance levels and open sluices.
    floor(26, 32, 8, -14, -11, PLANK)
    for z in range(-32, 33):
        x = 68 + z * z // 170
        for y in range(9, 32):
            a = x - (31 - y) // 3
            for u in range(a, x + 5):
                if 14 <= y <= 18 and x <= u <= x + 2:
                    continue
                put(
                    u,
                    y,
                    z,
                    COPPER if y in (12, 26) else TILE if z % 10 in (0, 1) else STONE,
                )
            if z % 10 in (4, 5, 6, 7) and y <= 27:
                put(a - 1, y, z, WATER)
        floor(x - 3, x + 5, 31, z, z, TILE)
        floor(x - 7, x + 2, 19, z, z, BEAM)
        if z % 10 == 0:
            put(x - 2, 32, z, LAMP)
    for s in [-1, 1]:
        z = 23 * s
        # The lower lane passes underneath the cantilevered battery.
        floor(27, 75, 22, z - 3, z + 3, TILE)
        for x in range(30, 75, 9):
            box(x, 8, z + 3 * s, 1, 15, 1, STONE)
            box(x, 18, z + 3 * s, 1, 2, 1, COPPER)
            line((x, 14, z + s * 3), (x, 21, z - s * 3), BEAM)
            box(x, 23, z + 3 * s, 1, 1, 0, BEAM)
        flight(62, 8, z, WEST, 14)
        flight(30, 8, z, EAST, 14)
        floor(45, 47, 22, z - 2, z + 2, TILE)
        floor(72, 76, 31, z - 2, z + 2, TILE)
        ladder(32, 8, z - s * 2, 22)
        box(71, 31, z, 3, 7, 3, BEAM)
        box(71, 34, z, 3, 2, 3, LEAF)
        box(71, 38, z, 4, 1, 4, COPPER)
        box(71, 32, z, 3, 3, 1, AIR)
        flight(62, 22, z, EAST, 9)
        box(71, 32, z, 1, 3, 3, AIR)
        ladder(68, 31, z + 2, 38)
        floor(32, 47, 13, s * 5 - 1, s * 5 + 1, BEAM)
        box(42, 9, s * 5, 1, 5, 0, COPPER)
        box(37, 14, s * 5, 2, 1, 0, FLARE)
        flight(52, 8, s * 5, WEST, 5, 0)
    # Grated trench across the crest, with a service staircase on the inside.
    floor(64, 71, 31, -12, 12, PLANK)
    flight(54, 8, 0, EAST, 11)
    floor(66, 68, 19, -2, 2, BEAM)
    flight(66, 19, 0, NORTH, 12, 0)

    # Signal gantry with hazard stripes and a cantilever above the spillway.
    for z in (20, 26):
        line((36, 22, z), (29, 26, z), BEAM)
        box(30, 22, z, 0, 9, 0, BEAM)
        for h in (24, 26, 28, 30):
            put(30, h, z, COPPER)
        put(30, 31, z, LAMP)
    floor(27, 33, 26, 21, 25, BEAM)
    floor(27, 33, 27, 20, 26, TILE)
    for z in range(20, 27, 2):
        put(27, 26, z, COPPER)
    flight(38, 22, 23, WEST, 5)


def caldera():
    # The arena bowl slopes up in concentric rows. An arcade under the seating
    # offers a covered flank with entrances between the marble piers.
    for x in range(32, 105):
        for z in range(-36, 37):
            r = round(hypot(x - 61, z))
            if r > 35 and not (x < 61 and abs(z) <= 26):
                continue
            h = 8 + max(0, r - 16) * 2 // 3
            if x < 61:
                h = 8 + max(0, abs(z) - 12)
            h = min(21, h)
            # Recess the foundation behind the arena lip down to the lava rock.
            if x >= 34 and r <= 33:
                for y in range(3):
                    put(x, y, z, BASALT)
            for y in range(3, h + 1):
                if (
                    9 <= y <= 13
                    and h >= 16
                    and ((x < 61 and 20 <= abs(z) <= 25) or (x >= 61 and 28 <= r <= 33))
                ):
                    continue
                b = PLANK if y == h else STONE if y % 4 else SOIL
                if y == h and h == 8:
                    b = TURF
                if y == h and h % 3 == 0:
                    b = TILE
                put(x, y, z, b)
    last = None
    for i in range(-9, 10):
        a = i * pi / 18
        x, z = round(61 + 33 * cos(a)), round(33 * sin(a))
        box(x, 19, z, 1, 13, 1, FLUTED)
        box(x, 26, z, 2, 1, 2, COPPER)
        box(x, 31, z, 2, 2, 2, MARBLE)
        # The client mounts waving team pennants on alternate capitals.
        if last is not None:
            line(last, (x, 32, z), TILE, 1)
            line((last[0], 29, last[2]), (x, 29, z), COPPER)
        last = (x, 32, z)
    for s in [-1, 1]:
        for x in [39, 51, 60]:
            box(x, 9, 18 * s, 1, 5, 7, AIR)
            floor(x - 1, x + 1, 8, 18 * s - 7, 18 * s + 7, STONE)
        floor(35, 60, 18, 23 * s - 1, 23 * s + 1, TILE)
        for h in range(19, 22):
            floor(35, 60, h, 23 * s - 1, 23 * s + 1, AIR)
        for x in [45, 56]:
            flight(x, 8, 12 * s, SOUTH if s > 0 else NORTH, 10)
        for x in [36, 42, 49, 58]:
            box(x, 19, 25 * s, 1, 2, 0, COPPER)
        ladder(39, 8, 22 * s, 18)
        ladder(52, 8, 22 * s, 18)
        for x in (44, 51):
            post(x, s * 5, 9, 6, FLUTED, 1.3)
        floor(42, 53, 15, s * 5 - 2, s * 5 + 2, COPPER)
        box(47, 14, s * 5, 2, 1, 0, FLARE)
        flight(59, 8, s * 7, WEST, 7, 0)
    # From the arena floor to the imperial box and the full upper arc.
    flight(77, 8, 0, EAST, 13, 2)
    floor(91, 95, 21, -4, 4, TILE)
    ladder(92, 21, 0, 33)

    # Cut a firing notch in the front seats of the opposite gallery.
    for y in range(19, 23):
        floor(32, 35, y, 22, 24, AIR)
    # An imperial box raised on a sandstone arch over the upper gallery.
    for z in (-26, -20):
        box(36, 17, z, 1, 8, 1, TILE)
        for y in (19, 23):
            box(36, y, z, 2, 1, 1, COPPER)
        box(36, 25, z, 0, 3, 0, TILE)
        put(36, 28, z, LAMP)
    floor(33, 39, 23, -26, -20, COPPER)
    floor(33, 39, 24, -26, -20, TILE)
    flight(45, 18, -23, WEST, 6)


def spires():
    # An orbital station, with a central docking tongue and detached satellites.
    for x in range(40, 132):
        for z in range(-42, 43):
            r = hypot(x - 89, z)
            if (x <= 92 and abs(z) <= 12) or 29 <= r <= 35 or r <= 12:
                for y in range(4, 9):
                    put(
                        x,
                        y,
                        z,
                        LEAF
                        if y == 6
                        else BASALT
                        if y < 8
                        else TURF
                        if abs(z) < 11
                        else PLANK,
                    )
            if 24 <= r <= 29:
                put(x, 14, z, BEAM)
                put(x, 15, z, LEAF if r < 25 or r > 28 else PLANK)
            if 15 <= r <= 19:
                put(x, 22, z, COPPER)
                put(x, 23, z, TILE)
    for i in range(12):
        a = i * pi / 6
        x, z = round(89 + 27 * cos(a)), round(27 * sin(a))
        line(
            (
                round(89 + 32 * cos(a)),
                7,
                round(32 * sin(a)),
            ),
            (x, 14, z),
            COPPER,
            1,
        )
        line((x, 14, z), (round(89 + 17 * cos(a)), 22, round(17 * sin(a))), BEAM, 1)
        disk(x, 15, z, 4, PLANK)
        put(x, 16, z, LAMP)
    orb(89, 43, 0, 20)
    for s in [-1, 1]:
        # Rail bridges run to the gun satellites. A second flight joins the inner ring.
        z = s * 22
        for y in range(5, 16):
            disk(49, y, z, 10 - (15 - y) * 0.65, BEAM if y % 4 else LEAF)
        disk(49, 15, z, 10, PLANK)
        disk(49, 15, z, 9, LEAF, 8)
        floor(49, 89, 15, z - 2, z + 2, PLANK)
        floor(49, 89, 15, z - 2, z - 2, LEAF)
        floor(49, 89, 15, z + 2, z + 2, LEAF)
        for x in (50, 69):
            floor(x - 2, x + 2, 8, 13 * s - 2, 13 * s + 2, TILE)
            flight(x, 8, 12 * s, SOUTH if s > 0 else NORTH, 7)
            floor(x - 2, x + 2, 15, 21 * s - 1, 21 * s + 1, PLANK)
        floor(85, 92, 15, 24 * s - 2, 24 * s + 2, PLANK)
        flight(89, 15, 25 * s, NORTH if s > 0 else SOUTH, 8)
        for x in (46, 55):
            spire(x, 15, 28 * s, 2, 8, BLOOM)
        floor(51, 63, 15, 6 * s - 2, 6 * s + 2, TILE)
        box(55, 16, 6 * s, 2, 1, 0, FLARE)
        flight(70, 8, 7 * s, WEST, 7, 0)
        floor(60, 64, 15, 11 * s - 3, 11 * s + 4, PLANK)
    disk(89, 23, 0, 9, PLANK)
    floor(70, 108, 23, -2, 2, LEAF)
    floor(87, 91, 23, -16, 16, LEAF)
    # Hollow the core of the sphere into a lookout reachable by ladder.
    ladder(87, 8, 0, 23)
    box(89, 43, 0, 11, 3, 2, AIR)
    box(89, 43, 0, 2, 3, 11, AIR)
    # Project past the equatorial hoop so the sight line down to the flag is open.
    box(73, 43, 0, 7, 4, 2, AIR)
    floor(66, 101, 42, -2, 2, TILE)
    for z in (-3, 3):
        floor(66, 78, 42, z, z, LEAF)
        put(66, 43, z, LAMP)
    floor(87, 91, 42, -12, 12, TILE)
    ladder(90, 23, 0, 42)

    # Stacked magnetic rings on the second satellite.
    for y, r, b in [(16, 4, COPPER), (17, 3, BEAM), (18, 3, BLOOM),
                    (19, 4, BEAM), (20, 5, LEAF)]:
        disk(46, y, -22, r, b)
    disk(46, 20, -22, 4, PLANK)
    for z in (-26, -18):
        spire(46, 21, z, 1, 4, BLOOM)
        put(46, 25, z, LAMP)
    flight(55, 15, -22, WEST, 5)


def highlands():
    random.seed(15)
    load_ground()
    pagoda(76, 41, 0, 9, 3)
    for s in [-1, 1]:
        gate(94, 32, s * 37, 6)
        pagoda(130, 45, s * 39, 7, 2)
        for x, z in [
            (42, 14),
            (55, 32),
            (74, 44),
            (87, 26),
            (115, 44),
            (116, 31),
            (25, 9),
        ]:
            tree(x, s * z, random.randint(6, 10))

    # Lantern houses at the two cliff approaches. Cut back the old tree
    # crowns and give the stair foot a wide, level landing.
    y = 35
    for z in (-24, 24):
        box(23, 27, z, 4, 17, 4, AIR)
        box(23, 27, z - (5 if z > 0 else -5), 3, 7, 1, AIR)
        box(37, 27, z, 2, 5, 2, AIR)
        floor(35, 39, 26, z - 2, z + 2, STONE)
        for u in (-3, 3):
            for x in (21, 25):
                box(x, 26, z + u, 0, y - 25, 0, BEAM)
                put(x, y - 2, z + u, LAMP)
                put(x, y + 1, z + u, COPPER)
            box(23, y + 1, z + u, 3, 1, 0, BEAM)
        for h in range(30, y, 5):
            box(23, h, z, 4, 1, 4, PLANK)
            box(23, h + 1, z, 3, 1, 3, COPPER)
            for u in (-4, 4):
                for v in (-4, 4):
                    put(23 + u, h + 1, z + v, PLANK)
        box(23, y, z, 4, 1, 3, PLANK)
        box(23, y + 1, z, 4, 4, 2, AIR)
        # A curved lintel frames the stair exit, above the gunner's sight line.
        for u in (-3, 3):
            box(25, y + 1, z + u, 0, 5, 0, COPPER)
            put(25, y + 4, z + u * 4 // 3, LAMP)
        box(25, y + 5, z, 0, 1, 5, BEAM)
        box(25, y + 6, z, 1, 1, 5, PLANK)
        for u in (-5, 5):
            box(25, y + 7, z + u, 1, 1, 0, PLANK)
        flight(27 + y - 26, 26, z, WEST, y - 26)
        # Leave a clear path through the lower storey to the ladder.
        box(23, 27, z - 2, 0, 3, 2, AIR)
        ladder(23, 26, z - 2, y)


def summit_court():
    # Keep the entire rim level with spawn. The compass points mark bridge lanes.
    x = 91
    for radius, material in [
        (24.5, SLATE), (23.5, PATINA), (22.5, MARBLE), (16, COPPER),
        (15, BRICK), (14, MARBLE), (10, PATINA), (9, SLATE),
    ]:
        disk(x, 8, 0, radius, material)
    for i in range(-23, 24):
        for j in range(-23, 24):
            long, short = sorted((abs(i), abs(j)), reverse=True)
            if long + 4 * short <= 14:
                put(x + i, 8, j, COPPER if short == 0 else MARBLE)
            elif long >= 17 and short <= 1:
                put(x + i, 8, j, PATINA if short else COPPER)

    # Recess the two original iron veins beside spawn into the paving.
    for side in (-1, 1):
        # A mined vein must not drop a teammate into the void.
        box(83, 7, 6 * side, 3, 1, 1, BASALT)
        for u in range(80, 87):
            put(u, 8, 6 * side, IRON)
            if 81 <= u <= 85:
                put(u, 8, 5 * side, IRON)

    # Offset the colonnade half a bay to leave the axes and diagonals clear.
    for i in range(16):
        angle = (i + 0.5) * pi / 8
        u, v = x + round(19 * cos(angle)), round(19 * sin(angle))
        disk(u, 9, v, 2, MARBLE)
        disk(u, 10, v, 1.5, PATINA)
        tower(u, 11, v, 1.3, 10, FLUTED)
        disk(u, 21, v, 1.5, COPPER)
        disk(u, 22, v, 2, MARBLE)
        disk(u, 23, v, 1.5, PATINA)

    # Four separate porticoes keep the bridge axes open to the sky.
    for u in range(-23, 24):
        for v in range(-23, 24):
            r = hypot(u, v)
            if min(abs(u), abs(v)) < 2 or not 15 <= r <= 23:
                continue
            put(x + u, 24, v, MARBLE)
            put(x + u, 25, v, COPPER if abs(r - 19) > 3 else PATINA)
            if abs(r - 19) < 2:
                put(x + u, 26, v, PATINA)


def summit_arcade():
    # Keep the middle of the sloping ring road free. The cutouts at the
    # western end expose both gun platforms and the stairs up to them.
    for u in range(-61, 62):
        for v in range(-61, 62):
            r = hypot(u, v)
            if not 46 <= r <= 61 or abs(u) < 10 or abs(v) < (23 if u < 0 else 10):
                continue
            x = 91 + u
            edge = min(r - 46, 61 - r)
            put(x, 27, v, MARBLE if edge < 3 else TILE)
            put(x, 28, v, COPPER if edge < 1 else PATINA)
            if edge >= 2:
                put(x, 29, v, PATINA)
            if edge >= 5:
                put(x, 30, v, COPPER if edge > 7 else PATINA)

    for side in (-1, 1):
        for angle in range(15, 151, 15):
            if angle == 90:
                continue
            a = radians(angle)
            # Piers set into the inner and outer lips of the road.
            y = 14 if angle <= 30 else 10 if 75 <= angle <= 105 else 12
            for radius in (49, 58):
                x, z = 91 + round(radius * cos(a)), side * round(radius * sin(a))
                for j in range(5, y):
                    disk(x, j, z, 2 if j < y - 2 else 3, SLATE)
                disk(x, y, z, 3, MARBLE)
                disk(x, y + 1, z, 2, PATINA)
                tower(x, y + 2, z, 1.5, 23 - y, FLUTED)
                disk(x, 25, z, 2, COPPER)
                disk(x, 26, z, 2.5, MARBLE)
                put(x, 30, z, LAMP)

        # Project scalloped planting terraces beyond the outer cornice.
        for angle, y, height in [
            (23, 14, 26), (52, 12, 31), (68, 11, 23),
            (112, 11, 26), (137, 12, 32), (151, 11, 22),
        ]:
            a = radians(angle)
            x, z = 91 + round(65 * cos(a)), side * round(65 * sin(a))
            for j in range(5):
                disk(x, y - 5 + j, z, 3 + j, SLATE if j < 4 else COPPER)
            disk(x, y, z, 7, MARBLE)
            disk(x, y, z, 5, TURF)
            disk(x, y, z, 4, SOIL)
            box(x, y + 1, z, 1, height // 2, 1, BARK)
            for j in range(height - 6):
                t = j / (height - 7)
                radius = 0.6 + 3.6 * (1 - t) ** 0.6 + (j % 4) * 0.26
                disk(x, y + 7 + j, z, radius, LEAF)


def summit():
    summit_court()
    summit_arcade()
    for x, z, y in turrets():
        temple(x, y, z)
    for u in [-1, 1]:
        for v in range(-3, 4):
            box(91 + v, 1, 48 * u, 0, 11, 0, WATER)

    # Two marble rotundas face the bridge. Start the stairs on the inner
    # beach so the crew need not double back along the outer shoreline.
    for s in (-1, 1):
        x, z = 37, 18 * s
        box(x, 12, z, 5, 13, 5, AIR)
        for h in (10, 11, 17, 18, 19):
            disk(x, h, z, 5, COPPER if h in (11, 18) else MARBLE)
        for j in range(8):
            a = pi * j / 4
            u, v = round(x + 3 * cos(a)), round(z + 3 * sin(a))
            box(u, 10, v, 0, 9, 0, FLUTED)
            put(u, 16, v, PATINA)
        for v in (-4, 4):
            box(x, 20, z + v, 0, 2, 0, MARBLE)
            put(x, 22, z + v, LAMP)
        floor(33, 40, 9, 5 * s - 2, 5 * s + 2, STONE)
        for i in range(1, 10):
            box(39, 8, (5 + i) * s, 0, i, 0, BRICK)
        flight(39, 9, 5 * s, SOUTH if s > 0 else NORTH, 10)
        ladder(x - 1, 11, z, 19)


def bake(draw, front, width, height, depth):
    blocks.clear()
    ground.clear()
    draw()
    data = bytearray()
    previous = None
    for (x, y, z), material in sorted(blocks.items(), key=lambda item: item[0][::-1]):
        if not (0 < x < width and 0 <= y < height and abs(z) < depth):
            continue
        if x < front:
            continue
        if previous == (x - 1, y, z, material):
            data[-2] += 1
        else:
            data.extend((x, y, z + 128, 1, material))
        previous = x, y, z, material
    (MAP / "scenery" / (draw.__name__ + ".bin")).write_bytes(data)


if __name__ == "__main__":
    (MAP / "scenery").mkdir(exist_ok=True)
    bake(sunvault, 0, 48, 36, 24)
    bake(breakwater, 0, 48, 56, 72)
    bake(crags, 20, 96, 64, 32)
    bake(fjord, 26, 112, 72, 40)
    bake(caldera, 32, 120, 72, 40)
    bake(spires, 40, 136, 80, 48)
    bake(highlands, 0, 152, 80, 64)
    bake(summit, 0, 200, 80, 104)
