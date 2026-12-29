"""Checks against manually measured landmarks of the two bundled flights."""

import json
from pathlib import Path
import unittest
from zipfile import ZipFile
import head_pose as poses_module
from head_pose import head_pose, motion


class FlightTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.poses = {}
        for side in ("left", "right"):
            name = "move03" + side
            with ZipFile(
                Path(poses_module.__file__).resolve().parent / "atelier" / (name + ".loom")
            ) as z:
                tracks = json.loads(z.read("anchors"))
            cls.poses[side] = [head_pose(name, i, tracks) for i in range(len(tracks))]

    def test_crown_stays_on_scalp(self):
        landmarks = {
            "left": {
                180: 97,
                184: 99,
                188: 105,
                194: 110,
                202: 115,
                209: 121,
                212: 123,
                216: 125,
                222: 126,
            },
            "right": {
                202: 166,
                205: 164,
                208: 155,
                211: 153,
                213: 151,
                215: 147,
                218: 144,
                221: 142,
                224: 140,
                227: 136,
            },
        }
        for side, points in landmarks.items():
            for index, x in points.items():
                self.assertAlmostEqual(self.poses[side][index].x, x, delta=3.2, msg=(side, index))

    def test_no_jumps_or_drift_while_the_drawing_holds(self):
        for side, start, end in [("left", 171, 232), ("right", 198, 238)]:
            poses = self.poses[side]
            self.assertEqual(len(poses), 273)
            for i in range(start, end + 2):
                a, b = poses[i - 1], poses[i]
                self.assertLess(max(abs(a.x - b.x), abs(a.y - b.y), abs(a.roll - b.roll)), 3)
                if start < i <= end and i % 5 == 2:
                    self.assertEqual(a, b)

    def test_rear_flowers_swap_sides_and_pin_tracks_the_near_ear(self):
        for side, back in [("left", 197), ("right", 217)]:
            poses = self.poses[side]
            front = poses[0].flowers()
            rear = poses[back].flowers()
            self.assertLess(front[0][1], front[1][1])
            self.assertGreater(rear[0][1], rear[1][1])
            self.assertTrue(all(p[3] > 0.99 for p in rear))
        self.assertTrue(all(p.pin_opacity == 1 for p in self.poses["left"][181:214]))
        self.assertTrue(all(p.pin_opacity == 0 for p in self.poses["right"][208:218]))
        for i, x in [
            (218, 94),
            (219, 99),
            (220, 105),
            (221, 122),
            (222, 122),
            (223, 141),
            (224, 150),
        ]:
            pose = self.poses["right"][i]
            self.assertGreater(pose.pin_opacity, 0.65)
            self.assertAlmostEqual(pose.pin_x, x, delta=2.5)

    def test_takeoff_holds_are_still_then_the_head_moves_with_the_ink(self):
        for side, index in [("left", 37), ("right", 92)]:
            poses = self.poses[side]
            self.assertEqual(poses[index - 1], poses[index])
            self.assertGreater(poses[index].y - poses[index + 1].y, 9)
            self.assertGreater(poses[index].pin_y - poses[index + 1].pin_y, 9)

    def test_near_ear_on_the_return_from_left_flight(self):
        for i, x, y in [(208, 101, 73), (213, 126, 71), (218, 146, 69), (223, 158, 68)]:
            p = self.poses["left"][i]
            self.assertAlmostEqual(p.pin_x, x, delta=1.5)
            self.assertAlmostEqual(p.pin_y, y, delta=1.5)

    def test_pillow_tilt_and_jump_track_the_drawing(self):
        rest = motion("idle04")[70]
        self.assertAlmostEqual(rest.x, 56, delta=2)
        self.assertAlmostEqual(rest.y, 97, delta=2)
        self.assertAlmostEqual(rest.roll, -35, delta=3)
        jump = motion("18")
        self.assertAlmostEqual(jump[33].y - jump[34].y, 10, delta=1.5)
        self.assertAlmostEqual(jump[34].pin_y, 66, delta=1.5)
