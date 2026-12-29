using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;

namespace BailongAtelier {
    public sealed class Package {
        public readonly string Hash;
        public readonly long Size;
        public readonly Uri Url;
        public string FileName { get { return Path.GetFileName(Url.AbsolutePath); } }

        public Package(string row) {
            string[] values = row.Split(' ');
            Hash = values[0];
            Size = long.Parse(values[1], CultureInfo.InvariantCulture);
            Url = new Uri(values[2]);
            if (Url.Scheme != "https") throw new InvalidDataException(Url.Host);
        }

        public bool Matches(string path) {
            if (!File.Exists(path) || new FileInfo(path).Length != Size) return false;
            using (var input = File.OpenRead(path))
            using (var sha = SHA256.Create()) {
                var digest = BitConverter.ToString(sha.ComputeHash(input)).Replace("-", "");
                return Hash.Equals(digest, StringComparison.OrdinalIgnoreCase);
            }
        }

        public static Package[] Read(string name) {
            using (var sr = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream(name))) {
                return sr.ReadToEnd().Split(new[] {'\n', '\r'}, StringSplitOptions.RemoveEmptyEntries)
                    .Select(line => new Package(line)).ToArray();
            }
        }
    }

    // The distribution carries our extensions and lock files only. Each user's
    // original archives stay on their machine. No pip, shell commands or elevation.
    public sealed class Installer {
        public static readonly Package[] Upstream = Package.Read("upstream.lock");
        public static readonly Package[] Runtime = Package.Read("runtime.lock");
        public const string Version = "1.0.2";
        public const string Launcher = "BailongAtelier.exe";
        public const string Ready = "installed.version";
        public const string Owner = "atelier.version";
        public static readonly string Base = AppDomain.CurrentDomain.BaseDirectory;
        public static string DefaultFolder {
            get {
                return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "BailongAtelier", Version);
            }
        }
        public readonly string Root;
        readonly Action<int,string,string> report;
        public volatile bool Pause;
        string At(string name) { return Path.Combine(Root, name); }
        public bool Complete {
            get {
                return File.Exists(At(Ready)) && File.ReadAllText(At(Ready)) == Version
                    && File.Exists(At(Launcher)) && File.Exists(At("runtime/pythonw.exe"))
                    && File.Exists(At("app/pet.py")) && File.Exists(At("app/costume.motion"));
            }
        }

        public Installer(string folder, Action<int,string,string> progress) {
            Root = Path.GetFullPath(folder);
            report = progress;
        }

        static void RejectJunction(string path) {
            if ((Directory.Exists(path) || File.Exists(path)) &&
                (File.GetAttributes(path) & FileAttributes.ReparsePoint) != 0)
                throw new IOException("请使用普通文件夹 / Choose a regular folder");
        }

        static void Extract(ZipArchive zip, string folder) {
            string prefix = Path.GetFullPath(folder).TrimEnd('\\') + "\\";
            foreach (var entry in zip.Entries) {
                if (entry.Name == "") continue;
                string path = Path.GetFullPath(Path.Combine(prefix, entry.FullName));
                if (!path.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("Archive path outside destination");
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                using (var input = entry.Open())
                using (var output = File.Create(path)) input.CopyTo(output);
            }
        }

        void CheckPause() {
            if (Pause) throw new OperationCanceledException();
        }

        string Fetch(Package package, int index) {
            string file = package.FileName;
            if (package.Url.Host != "www.python.org" && package.Url.Host != "files.pythonhosted.org")
                throw new InvalidDataException("Unknown package host");
            string cache = At("downloads/" + file);
            // Reuse only packages that match this release's pinned size and SHA-256.
            foreach (var path in new [] {
                Path.Combine(Base, "deps", file), cache,
                Path.Combine(Root, "..", "1.0.1", "downloads", file),
                Path.Combine(Root, "..", "1.0.0", "downloads", file)
            }) {
                if (package.Matches(path)) return path;
            }
            var request = (HttpWebRequest) WebRequest.Create(package.Url);
            request.UserAgent = "BailongAtelier-Setup/" + Version;
            request.Timeout = 35000;
            request.ReadWriteTimeout = 45000;
            try {
                using (var reply = (HttpWebResponse) request.GetResponse())
                using (var stream = reply.GetResponseStream())
                using (var target = File.Create(cache)) {
                    long total = 0;
                    byte[] buf = new byte[131072];
                    var clock = Stopwatch.StartNew();
                    int read;
                    while ((read = stream.Read(buf, 0, buf.Length)) > 0) {
                        CheckPause();
                        total += read;
                        if (total > package.Size) throw new InvalidDataException(file);
                        target.Write(buf, 0, read);
                        if (clock.ElapsedMilliseconds > 250) {
                            var suffix = String.Format(CultureInfo.InvariantCulture, "  {0:0.0} / {1:0.0} MB",
                                total/1e6, package.Size/1e6);
                            report(3 + index * 2, "下载 " + file.Split('-')[0] + suffix,
                                "Downloading " + file.Split('-')[0] + suffix);
                            clock.Restart();
                        }
                    }
                }
            } catch (WebException) {
                throw new IOException("无法下载 / Download failed · " + package.Url.Host + "\n" + file +
                    "\n请检查网络后重试，或参照离线教程。\nCheck your connection or use the offline guide.");
            }
            if (!package.Matches(cache))
                throw new InvalidDataException("运行库校验失败 / Checksum mismatch · " + file);
            return cache;
        }

        void RuntimeFiles() {
            ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
            Directory.CreateDirectory(At("downloads"));
            Directory.CreateDirectory(At("runtime"));
            for (int i = 0; i < Runtime.Length; i++) {
                CheckPause();
                string step = (i+1) + "/" + Runtime.Length + "  " + Runtime[i].FileName.Split('-')[0];
                report(3+i*2, "准备运行库  " + step, "Preparing runtime  " + step);
                var file = Fetch(Runtime[i], i);
                using (var zip = ZipFile.OpenRead(file)) Extract(zip, At("runtime"));
            }
            File.WriteAllText(At("runtime/python312._pth"),
                "python312.zip\r\n.\r\n../app\r\n../atelier/pipeline\r\n", Encoding.ASCII);
        }

        public static string Quote(string text) {
            if (text.IndexOf('"') != -1) throw new ArgumentException("Invalid file name");
            return "\"" + text + "\"";
        }

        void Prepare(string source, string windows) {
            var flag = At("atelier/pause.txt");
            File.WriteAllText(flag, "", Encoding.ASCII);
            var info = new ProcessStartInfo {
                FileName = At("runtime/python.exe"), WorkingDirectory = Root,
                Arguments = "-B -u -X utf8 atelier/pipeline/install.py . " + Quote(source) + " " + Quote(windows),
                UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true,
                RedirectStandardError = true, StandardErrorEncoding = Encoding.UTF8,
                StandardOutputEncoding = Encoding.UTF8
            };
            info.EnvironmentVariables["QT_QPA_PLATFORM"] = "offscreen";
            using (var p = Process.Start(info)) {
                var errors = p.StandardError.ReadToEndAsync();
                bool requested = false;
                string line;
                while ((line = p.StandardOutput.ReadLine()) != null) {
                    if (Pause && !requested) {
                        File.WriteAllText(flag, "pause", Encoding.ASCII);
                        requested = true;
                    }
                    if (line == "IMPORT") report(20, "读取原版并接入增强功能", "Importing the local archives");
                    if (line == "CHECK") report(99, "检查衣橱、动作和对话框", "Checking outfits, actions and chat");
                    if (!line.StartsWith("FRAME ") && !line.StartsWith("CLIP ")) continue;
                    string[] parts = line.Split(' ');
                    int done = int.Parse(parts[1]), total = int.Parse(parts[2]);
                    string step = "  " + done + " / " + total;
                    report(21 + 77 * done / total, "在本机制作衣服与动作" + step + " 帧", "Fitting outfits locally" + step + " frames");
                }
                p.WaitForExit();
                if (p.ExitCode == 75) throw new OperationCanceledException();
                if (p.ExitCode != 0) {
                    File.WriteAllText(At("setup-error.txt"), errors.Result);
                    throw new IOException("本机准备失败，请查看安装目录里的 setup-error.txt。\nLocal setup failed. See setup-error.txt in the installation folder.");
                }
            }
        }

        public void Install(string source, string windows) {
            if (Complete) return;
            source = Path.GetFullPath(source);
            windows = Path.GetFullPath(windows);
            report(1, "核对原作者的两个压缩包", "Verifying both original archives");
            string[] inputs = {source, windows};
            for (int i = 0; i < inputs.Length; i++) {
                if (!Upstream[i].Matches(inputs[i]))
                    throw new InvalidDataException("文件不匹配，请从原作者重新下载。\nDownload the original file again.\n" + Upstream[i].FileName);
            }
            RejectJunction(Root);
            Directory.CreateDirectory(Root);
            if (Directory.EnumerateFileSystemEntries(Root).Any() &&
                (!File.Exists(At(Owner)) || File.ReadAllText(At(Owner)) != Version))
                throw new IOException("请选择空目录 / Choose an empty directory");
            foreach (var item in Directory.EnumerateFileSystemEntries(Root)) RejectJunction(item);
            File.WriteAllText(At(Owner), Version, Encoding.ASCII);
            using (var lease = File.Open(At("setup.lock"), FileMode.OpenOrCreate, FileAccess.Write, FileShare.None)) {
                CheckPause();
                using (var content = Assembly.GetExecutingAssembly().GetManifestResourceStream("extension.zip"))
                using (var zip = new ZipArchive(content, ZipArchiveMode.Read)) Extract(zip, Root);
                RuntimeFiles();
                CheckPause();
                Prepare(source, windows);
                File.WriteAllText(At(Ready), Version, Encoding.ASCII);
                report(100, "安装完成", "Installation complete");
            }
        }
    }
}
