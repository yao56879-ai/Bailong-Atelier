"""Exercise the actual renderer with the locally imported outfits."""

import unittest
from pet import Pet


class DressingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        from PySide6.QtWidgets import QApplication

        cls.app = QApplication.instance() or QApplication([])
        cls.pet = Pet()
        cls.pet.tick.stop()

    @classmethod
    def tearDownClass(cls):
        cls.pet.close()

    def test_full_outfit_and_protected_foreground(self):
        from seasons import OUTFITS
        from costumes import Tailor

        engine = Tailor(self.pet.clips.path)

        def changed(a, b, x, y):
            src = a.pixelColor(x * 2, y * 2).getRgb()[:3]
            dst = b.pixelColor(x * 2, y * 2).getRgb()[:3]
            return max(abs(i - j) for i, j in zip(src, dst)) > 16

        try:
            by_name = {c.name: c for c in self.pet.pinned_frames.values()}
            for name, idx, clothes, props in (
                ("idle", 0, [(109, 215), (128, 217), (121, 229)], [(119, 213), (195, 154)]),
                ("21", 68, [(167, 167)], []),
                ("22", 45, [], [(94, 152)]),
                ("idle03", 66, [(221, 155)], [(82, 214)]),
                ("work03", 60, [], [(112, 154)]),
                ("work02", 65, [], [(88, 161)]),
                ("idle04", 80, [], [(61, 191)]),
            ):
                base = by_name[name].image(idx)
                for style in list(OUTFITS)[1:]:
                    with self.subTest(name=name, style=style):
                        dressed = engine.dress(base, name, idx, style)
                        for x, y in clothes:
                            self.assertTrue(changed(base, dressed, x, y), (x, y))
                        for x, y in props:
                            self.assertFalse(changed(base, dressed, x, y), (x, y))
        finally:
            engine.close()

    def test_held_outfits_are_identical_after_seeking(self):
        from seasons import OUTFITS

        by_name = {c.name: c for c in self.pet.pinned_frames.values()}
        for k, i in [("move03left", 37), ("move03right", 92)]:
            clip = by_name[k]
            for style in list(OUTFITS)[1:]:
                a = self.pet.clips.frame(clip, i, style, 256).toImage()
                self.pet.clips.cache.clear()
                b = self.pet.clips.frame(clip, i - 1, style, 256).toImage()
                self.assertEqual(a, b, (k, i, style))

    def test_effects_tail_and_sleeve_crossings(self):
        from seasons import OUTFITS

        by_name = {c.name: c for c in self.pet.pinned_frames.values()}
        for k, i, x, y in [("20", 45, 129, 135), ("17", 74, 128, 147), ("idle06", 85, 112, 138)]:
            clip = by_name[k]
            for style in list(OUTFITS)[1:]:
                before = self.pet.clips.frame(clip, i, "white", 512).toImage()
                after = self.pet.clips.frame(clip, i, style, 512).toImage()
                self.assertEqual(
                    before.pixelColor(2 * x, 2 * y), after.pixelColor(2 * x, 2 * y), (k, style)
                )
        # The blue work outfit's yellow sleeves pass in front of the pocket.
        for k, i, x, y in [("09", 42, 126, 152), ("14", 37, 114, 148), ("move02", 122, 147, 161)]:
            image = self.pet.clips.frame(by_name[k], i, "labor", 512).toImage()
            pixel = image.pixelColor(x * 2, y * 2)
            self.assertGreater(pixel.red() - pixel.blue(), 60, k)

    def test_heart_tail_closes_inside_canvas(self):
        heart = next(c for c in self.pet.pinned_frames.values() if c.name == "20")
        for index in range(33, 49):
            frame = heart.image(index)
            self.assertLess(max(frame.pixelColor(511, y).alpha() for y in range(300, 397)), 40)
            self.assertTrue(any(frame.pixelColor(504, y).alpha() > 128 for y in range(300, 397)))
