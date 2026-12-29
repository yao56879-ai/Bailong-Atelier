using System;
using System.Diagnostics;
using System.Drawing;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Windows.Forms;

[assembly: AssemblyTitle("Bailong Atelier Setup")]
[assembly: AssemblyDescription("Local enhancement installer for Bailong Desktop Pet v0.5.1")]
[assembly: AssemblyVersion("1.0.2.0")]
namespace BailongAtelier {
    public class SetupWindow : Form {
        const string Official = "https://github.com/jingh12312-rgb/bailong-desktop-pet/releases/tag/v0.5.1";
        readonly Color ink = Color.FromArgb(48, 40, 66);
        readonly Color secondary = Color.FromArgb(98, 86, 119);
        readonly Color soft = Color.FromArgb(242, 238, 249);
        readonly Color border = Color.FromArgb(227, 221, 236);
        readonly Color ok = Color.FromArgb(27, 110, 85);
        readonly float scale;
        readonly string[] selected = new string[2];
        readonly Label[] roles = new Label[2], names = new Label[2];
        readonly Button[] choose = new Button[2];
        readonly Label title, intro, folderLabel, folder, hint, status;
        readonly Button language, primary, browse;
        readonly LinkLabel author;
        readonly CheckBox shortcut;
        readonly Panel filled;
        string destination;
        bool en, busy, done, paused;
        string statusZh = "", statusEn = "";
        Installer job;
        int progress;

        int D(int unit) { return (int)Math.Round(unit * scale); }
        string T(string zh, string english) { return en ? english : zh; }
        Font TypeFace(float px, bool bold) {
            return new Font("Microsoft YaHei UI", px * scale, bold ? FontStyle.Bold : FontStyle.Regular, GraphicsUnit.Pixel);
        }
        TControl Place<TControl>(TControl c, int x, int y, int w, int h) where TControl : Control {
            c.SetBounds(D(x), D(y), D(w), D(h));
            Controls.Add(c);
            return c;
        }
        Label Caption(int x, int y, int w, int h, int size, bool bold) {
            return Place(new Label { Font = TypeFace(size, bold), ForeColor = bold ? ink : secondary,
                TextAlign = ContentAlignment.MiddleLeft, AutoEllipsis = true, UseMnemonic = false }, x, y, w, h);
        }
        Button ActionButton(int x, int y, int w, int h, bool accent) {
            var b = Place(new Button { Cursor = Cursors.Hand, FlatStyle = FlatStyle.Flat,
                Font = TypeFace(accent ? 15 : 13, true), BackColor = accent ? Brand.Violet : soft,
                ForeColor = accent ? Color.White : Brand.Violet, UseVisualStyleBackColor = false }, x, y, w, h);
            b.FlatAppearance.BorderSize = 0;
            b.FlatAppearance.MouseOverBackColor = accent ? Color.FromArgb(89,56,149) : Color.FromArgb(230,222,246);
            return b;
        }
        void Rule(int y) { Place(new Panel { BackColor = border }, 32, y, 596, 1); }

        public SetupWindow(string installDirectory, string inputDirectory, bool english) {
            destination = installDirectory;
            en = english;
            using (Graphics graphics = CreateGraphics()) {
                var screen = Screen.FromControl(this).WorkingArea;
                scale = Math.Min(graphics.DpiX / 96f, Math.Min((screen.Width-40) / 660f, (screen.Height-66) / 510f));
            }
            AutoScaleMode = AutoScaleMode.None;
            DoubleBuffered = true;
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;
            ClientSize = new Size(D(660), D(510));
            Font = TypeFace(14, false);
            BackColor = Color.White;
            ForeColor = ink;
            Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            Place(new PictureBox { Image = Brand.Mark(D(52)) }, 32, 28, 52, 52);
            title = Caption(100, 23, 408, 36, 23, true);
            intro = Caption(100, 58, 440, 24, 13, false);
            language = ActionButton(543, 32, 85, 34, false);
            language.Click += delegate { en = !en; Render(); };
            author = Place(new LinkLabel {
                AutoSize = false, TextAlign = ContentAlignment.MiddleLeft, Font = TypeFace(14, true),
                LinkColor = Brand.Violet, ActiveLinkColor = ink, VisitedLinkColor = Brand.Violet,
                LinkBehavior = LinkBehavior.HoverUnderline, Cursor = Cursors.Hand
            }, 32, 98, 596, 30);
            author.LinkClicked += delegate {
                try { Process.Start(new ProcessStartInfo(Official) { UseShellExecute = true }); }
                catch { MessageBox.Show(Official, Text); }
            };
            Rule(136);
            for (int row = 0; row < 2; row++) {
                int k = 1 - row, top = 146 + row*72;
                roles[k] = Caption(32, top, 470, 25, 15, true);
                names[k] = Caption(32, top+25, 480, 24, 13, false);
                choose[k] = ActionButton(528, top+6, 100, 36, false);
                choose[k].Click += delegate { Pick(k); };
                Rule(top + 61);
            }
            folderLabel = Caption(32, 291, 480, 26, 15, true);
            folder = Caption(32, 317, 475, 24, 13, false);
            browse = ActionButton(528, 297, 100, 36, false);
            browse.Click += delegate { PickFolder(); };
            shortcut = Place(new CheckBox { Checked = true, AutoSize = false, Font = TypeFace(14, false) },
                34, 350, 565, 28);
            var track = Place(new Panel { BackColor = soft }, 32, 391, 596, 5);
            filled = new Panel { BackColor = Brand.Violet, Height = track.Height, Width = 0 };
            track.Controls.Add(filled);
            status = Caption(32, 408, 424, 30, 14, true);
            hint = Caption(32, 436, 432, 56, 13, false);
            hint.TextAlign = ContentAlignment.TopLeft;
            primary = ActionButton(472, 420, 156, 48, true);
            primary.Click += delegate { Proceed(); };
            AcceptButton = primary;
            FormClosing += delegate(object sender, FormClosingEventArgs e) {
                if (busy) { e.Cancel = true; RequestPause(); }
            };
            Discover(inputDirectory);
            done = new Installer(destination, null).Complete;
            Render();
        }

        void Discover(string directory) {
            for (int i = 0; i < selected.Length; i++) {
                string path = Path.Combine(directory, Installer.Upstream[i].FileName);
                if (selected[i] == null && File.Exists(path)) selected[i] = path;
            }
        }
        void Render() {
            Text = T("白龙娘增强版安装助手", "Bailong Atelier Setup") + " " + Installer.Version;
            title.Text = done ? T("衣橱准备好啦", "Your wardrobe is ready") : T("安装白龙娘增强版", "Install Bailong Atelier");
            intro.Text = T("独立安装，保留原版桌宠和原有设置。", "A separate installation keeps your original pet intact.");
            language.Text = T("English", "简体中文");
            author.Text = done ? T("查看原作者的 GitHub 发布页 ↗", "Visit the original GitHub release ↗")
                : T("从原作者 GitHub 下载两个 ZIP，保留压缩包即可 ↗", "Get both ZIPs from the original GitHub release. Keep them zipped. ↗");
            for (int i = 0; i < selected.Length; i++) {
                string label = i == 1 ? T("Windows 版与角色动画", "Windows app and animations")
                                      : T("原版源码", "Original source");
                roles[i].Text = label;
                bool found = selected[i] != null;
                string file = found ? Path.GetFileName(selected[i]) : Installer.Upstream[i].FileName;
                names[i].Text = done ? T("已导入本机", "Imported locally") : file;
                names[i].ForeColor = found || done ? ok : secondary;
                choose[i].Text = done ? T("已导入", "Imported") : found ? T("更换文件", "Change") : T("选择 ZIP", "Select ZIP");
                choose[i].AccessibleName = label + " " + choose[i].Text;
                choose[i].Enabled = !busy && !done;
            }
            folderLabel.Text = T("安装位置", "Installation folder");
            folder.Text = destination;
            browse.Text = done ? T("打开目录", "Open") : T("更改位置", "Change");
            browse.Enabled = !busy;
            shortcut.Text = T("创建桌面快捷方式　", "Create a desktop shortcut for ") + ShortcutName;
            shortcut.Enabled = !busy;
            shortcut.Visible = !done;
            primary.Enabled = !busy || !job.Pause;
            primary.Text = done ? T("启动白龙娘", "Launch pet") : busy ? (job.Pause ? T("正在暂停", "Pausing") : T("暂停安装", "Pause"))
                : paused ? T("继续安装", "Resume") : T("开始安装", "Install");
            string initial = selected[0] != null && selected[1] != null ?
                T("已找到两个压缩包，安装时会校验文件。", "Both ZIPs found. Setup will verify them.") :
                T("请选好两个原版压缩包。", "Select both original archives.");
            status.Text = done ? T("安装完成，右键桌宠可以打开控制面板。", "Installed. Right-click the pet for its controls.") :
                busy ? T(statusZh,statusEn) : paused ? T("已暂停，完成的动作会保留。","Paused. Completed clips are saved.") : initial;
            hint.Text = done ? T("请先退出旧版，再启动新版。对话与额度需要登录 Codex。", "Exit the older version before launching. For chat and quota,\nsign in to Codex.") :
                busy ? T("首次制作可能超过半小时，可以最小化窗口。\n暂停后，已完成的动作会保留。", "First setup can take over 30 minutes. You can minimize\nthis window or pause. Completed clips are saved.") :
                T("首次安装会下载约 157 MB 运行库，并在本机生成动作。\n建议预留 2 GB 空间。无需安装 Python。", "Setup downloads 157 MB of libraries and fits outfits locally.\nAllow 2 GB of free space. No Python installation needed.");
            filled.Width = D(596) * (done ? 100 : progress) / 100;
        }
        void Pick(int i) {
            using (var box = new OpenFileDialog { Filter = "ZIP (*.zip)|*.zip",
                    Title = Installer.Upstream[i].FileName, RestoreDirectory = true }) {
                if (box.ShowDialog(this) != DialogResult.OK) return;
                int target = i;
                if (new FileInfo(box.FileName).Length == Installer.Upstream[1-i].Size) target = 1-i;
                selected[target] = box.FileName;
                Discover(Path.GetDirectoryName(box.FileName));
                Render();
            }
        }
        void PickFolder() {
            if (done) {
                Process.Start(new ProcessStartInfo(destination) { UseShellExecute = true }); return;
            }
            using (var box = new FolderBrowserDialog()) {
                box.Description = T("选择存放位置，程序会新建 BailongAtelier 文件夹。",
                                    "Choose a location. Setup creates a BailongAtelier subfolder.");
                if (box.ShowDialog(this) != DialogResult.OK) return;
                destination = Path.Combine(box.SelectedPath, "BailongAtelier", Installer.Version);
                done = new Installer(destination, null).Complete;
                paused = false; progress = 0;
                Render();
            }
        }
        void RequestPause() {
            job.Pause = true;
            statusZh = "正在保存进度…"; statusEn = "Saving progress…";
            Render();
        }
        void SetProgress(int value, string zh, string english) {
            BeginInvoke((Action) delegate {
                if (!busy || job.Pause) return;
                progress = value; statusZh = zh; statusEn = english;
                status.Text = T(zh, english);
                filled.Width = D(596) * value / 100;
            });
        }
        string ShortcutName { get { return T("白龙娘增强版", "Bailong Atelier") + " " + Installer.Version; } }
        void MakeShortcut() {
            string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
            if (String.IsNullOrWhiteSpace(desktop)) throw new IOException();
            string file = Path.Combine(desktop, ShortcutName + ".lnk");
            if (File.Exists(file)) throw new IOException();
            dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
            dynamic link = shell.CreateShortcut(file);
            link.TargetPath = Path.Combine(destination, Installer.Launcher);
            link.WorkingDirectory = destination;
            link.Description = "Bailong Atelier";
            link.Save();
        }
        void Finish(Exception error) {
            busy = false; done = job.Complete;
            paused = error is OperationCanceledException;
            Render();
            if (error != null && !paused) {
                MessageBox.Show(this, error.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
            } else if (done && shortcut.Checked) {
                try { MakeShortcut(); }
                catch { MessageBox.Show(this, T("已有同名快捷方式或桌面不可写。点“打开目录”即可找到 BailongAtelier.exe。",
                    "Shortcut already exists or desktop is unavailable. Click Open for BailongAtelier.exe."), Text); }
            }
        }
        void Proceed() {
            if (busy) { RequestPause(); return; }
            if (done) {
                try {
                    Process.Start(new ProcessStartInfo(Path.Combine(destination, Installer.Launcher), "--wardrobe") {
                        UseShellExecute = false, WorkingDirectory = destination });
                    Close();
                } catch (Exception e) { MessageBox.Show(this, e.Message, Text); }
                return;
            }
            for (int i = 1; i >= 0; --i) {
                if (!File.Exists(selected[i])) Pick(i);
                if (!File.Exists(selected[i])) return;
            }
            job = new Installer(destination, SetProgress);
            busy = true; progress = 0;
            statusZh = "正在准备安装"; statusEn = "Preparing setup";
            Render();
            ThreadPool.QueueUserWorkItem(delegate {
                Exception failure = null;
                try { job.Install(selected[0], selected[1]); }
                catch (Exception error) { failure = error; }
                BeginInvoke((Action)delegate { Finish(failure); });
            });
        }
    }

    static class Program {
        [STAThread]
        static void Main() {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            bool english = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName != "zh";
            Application.Run(new SetupWindow(Installer.DefaultFolder, Installer.Base, english));
        }
    }
}
