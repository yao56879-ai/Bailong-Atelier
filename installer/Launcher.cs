using System;
using System.Diagnostics;
using System.IO;
using System.Windows.Forms;
using System.Reflection;

[assembly: AssemblyTitle("Bailong Atelier")]
[assembly: AssemblyVersion("1.0.2.0")]

class Launch {
    [STAThread]
    static int Main(string[] args) {
        string root = AppDomain.CurrentDomain.BaseDirectory;
        try {
            if (!File.Exists(Path.Combine(root, "installed.version")))
                throw new IOException("请先完成安装。 Please finish setup first.");
            var options = new ProcessStartInfo {
                FileName = Path.Combine(root, "runtime", "pythonw.exe"),
                WorkingDirectory = root, UseShellExecute = false,
                Arguments = "-B -X utf8 app/pet.py" +
                    (Array.IndexOf(args, "--wardrobe") >= 0 ? " --wardrobe" : "")
            };
            using (var process = Process.Start(options)) {
                if (process.WaitForExit(2200) && process.ExitCode != 0)
                    throw new IOException("桌宠没有启动。请检查安装目录是否完整。\nCheck that your installation is intact.");
            }
            return 0;
        } catch (Exception e) {
            MessageBox.Show(e.Message, "Bailong Atelier", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            return 1;
        }
    }
}
