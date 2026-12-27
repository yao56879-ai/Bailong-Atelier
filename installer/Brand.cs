using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;

namespace BailongAtelier {
    public class Brand {
        public static readonly Color Violet = Color.FromArgb(107, 75, 166);
        public static Bitmap Mark(int size) {
            var bitmap = new Bitmap(size, size);
            using (Graphics g = Graphics.FromImage(bitmap))
            using (var background = new SolidBrush(Violet))
            using (var ink = new Pen(Color.White, 4.6f))
            using (var sparkle = new SolidBrush(Color.FromArgb(255, 219, 142))) {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.ScaleTransform(size / 64f, size / 64f);
                using (var box = new GraphicsPath()) {
                    box.AddArc(1, 1, 30, 30, 180, 90);
                    box.AddArc(33, 1, 30, 30, 270, 90);
                    box.AddArc(33, 33, 30, 30, 0, 90);
                    box.AddArc(1, 33, 30, 30, 90, 90);
                    box.CloseFigure();
                    g.FillPath(background, box);
                }
                ink.StartCap = ink.EndCap = LineCap.Round;
                ink.LineJoin = LineJoin.Round;
                g.DrawBezier(ink, 25, 20, 25, 10, 40, 11, 38, 20);
                g.DrawBezier(ink, 38, 20, 37, 24, 31, 24, 31, 30);
                g.DrawPolygon(ink, new [] {new Point(31,29), new Point(52,43),
                    new Point(51,46), new Point(13,46), new Point(12,43)});
                g.FillPolygon(sparkle, new [] { new Point(49,12), new Point(51,18), new Point(57,20),
                    new Point(51,22), new Point(49,28), new Point(47,22), new Point(41,20), new Point(47,18)});
            }
            return bitmap;
        }
#if ICON
        public static void Main(string[] args) {
            int[] sizes = {16, 24, 32, 48, 64, 128, 256};
            using (var file = new BinaryWriter(File.Create(args[0])))
            using (var images = new MemoryStream()) {
                file.Write((ushort)0); file.Write((ushort)1); file.Write((ushort)sizes.Length);
                foreach (int size in sizes) {
                    long start = images.Position;
                    using (Bitmap image = Mark(size)) image.Save(images, ImageFormat.Png);
                    file.Write((byte)size); file.Write((byte)size);
                    file.Write((ushort)0); file.Write((ushort)1); file.Write((ushort)32);
                    file.Write((int)(images.Position - start)); file.Write((int)(6 + sizes.Length*16 + start));
                }
                file.Write(images.ToArray());
            }
        }
#endif
    }
}
