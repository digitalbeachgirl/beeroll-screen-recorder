// Per-user Windows installer for BeeRoll Screen Recorder. Compiled twice by
// scripts/build-beeroll-windows.py with the C# compiler that ships in Windows
// (C# 5): with payload.zip embedded it is the installer, without it the
// uninstaller. `/S` runs either one without questions.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("BeeRoll Screen Recorder Setup")]
[assembly: AssemblyProduct("BeeRoll Screen Recorder")]
[assembly: AssemblyCompany("Amplif-AI Your Business")]
[assembly: AssemblyCopyright("Copyright © 2023-present Cap Software, Inc. AGPLv3.")]
[assembly: AssemblyVersion("0.6.3.0")]
[assembly: AssemblyFileVersion("0.6.3.0")]

static class Setup
{
    const string Name = "BeeRoll Screen Recorder";
    const string Version = "0.6.3";
    const string UninstallKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\BeeRollScreenRecorder";
    const string FileList = "installed-files.txt";

    static string Dir
    {
        get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", Name); }
    }

    static string Shortcut
    {
        get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), Name + ".lnk"); }
    }

    static string Exe { get { return Path.Combine(Dir, Name + ".exe"); } }

    [STAThread]
    static int Main(string[] args)
    {
        bool quiet = args.Any(a => a.Equals("/S", StringComparison.OrdinalIgnoreCase));
        Application.EnableVisualStyles();
        try
        {
            using (Stream payload = Assembly.GetExecutingAssembly().GetManifestResourceStream("payload.zip"))
                return payload == null ? Uninstall(quiet) : Install(payload, quiet);
        }
        catch (Exception error)
        {
            if (!quiet) MessageBox.Show("It did not work:\n\n" + error.Message, Name, MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }

    static bool Ask(string text)
    {
        return MessageBox.Show(text, Name, MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes;
    }

    // Files in use cannot be replaced, so wait until the app is closed.
    static bool WaitUntilClosed(bool quiet)
    {
        while (Process.GetProcessesByName(Name).Concat(Process.GetProcessesByName("cap-muxer")).Any(FromHere))
        {
            if (quiet) return false;
            if (MessageBox.Show("Close " + Name + " first (also the small icon near the clock), then click Retry.",
                    Name, MessageBoxButtons.RetryCancel, MessageBoxIcon.Warning) != DialogResult.Retry)
                return false;
        }
        return true;
    }

    static bool FromHere(Process process)
    {
        try { return process.MainModule.FileName.StartsWith(Dir + "\\", StringComparison.OrdinalIgnoreCase); }
        catch (Exception) { return false; }
    }

    static int Install(Stream payload, bool quiet)
    {
        if (!quiet && !Ask("Install " + Name + " " + Version + " for you on this computer?\n\nIt goes here:\n" + Dir +
                "\n\nIt is free software under the AGPLv3 license, based on Cap by Cap Software, Inc. " +
                "There is no warranty. The license files are installed with the app."))
            return 2;
        if (!WaitUntilClosed(quiet)) return 2;

        using (var wait = new Form { Text = Name, Width = 420, Height = 130, FormBorderStyle = FormBorderStyle.FixedDialog,
                   StartPosition = FormStartPosition.CenterScreen, ControlBox = false })
        {
            wait.Controls.Add(new Label { Text = "Installing. This takes a moment...", Dock = DockStyle.Fill,
                TextAlign = System.Drawing.ContentAlignment.MiddleCenter });
            if (!quiet) { wait.Show(); Application.DoEvents(); }

            var installed = new List<string>();
            long bytes = 0;
            using (var zip = new ZipArchive(payload, ZipArchiveMode.Read))
                foreach (var entry in zip.Entries.Where(e => e.Name.Length > 0))
                {
                    string target = Path.GetFullPath(Path.Combine(Dir, entry.FullName.Replace('/', '\\')));
                    if (!target.StartsWith(Dir + "\\", StringComparison.OrdinalIgnoreCase))
                        throw new InvalidDataException("Bad file name in the installer: " + entry.FullName);
                    Directory.CreateDirectory(Path.GetDirectoryName(target));
                    entry.ExtractToFile(target, true);
                    installed.Add(target.Substring(Dir.Length + 1));
                    bytes += entry.Length;
                    Application.DoEvents();
                }
            File.WriteAllLines(Path.Combine(Dir, FileList), installed);

            dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
            dynamic link = shell.CreateShortcut(Shortcut);
            link.TargetPath = Exe;
            link.WorkingDirectory = Dir;
            link.Description = Name;
            link.Save();

            using (RegistryKey key = Registry.CurrentUser.CreateSubKey(UninstallKey))
            {
                string remove = "\"" + Path.Combine(Dir, "Uninstall.exe") + "\"";
                key.SetValue("DisplayName", Name);
                key.SetValue("DisplayVersion", Version);
                key.SetValue("Publisher", "Amplif-AI Your Business");
                key.SetValue("DisplayIcon", Exe);
                key.SetValue("InstallLocation", Dir);
                key.SetValue("UninstallString", remove);
                key.SetValue("QuietUninstallString", remove + " /S");
                key.SetValue("EstimatedSize", (int)(bytes / 1024), RegistryValueKind.DWord);
                key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
            }
        }

        if (!quiet && Ask(Name + " is installed. You find it in the Start menu.\n\nOpen it now?"))
            Process.Start(new ProcessStartInfo(Exe) { WorkingDirectory = Dir, UseShellExecute = false });
        return 0;
    }

    // Removes only the files the installer wrote. Recordings and settings live
    // in another folder and are never touched.
    static int Uninstall(bool quiet)
    {
        if (!quiet && !Ask("Remove " + Name + " from this computer?\n\nYour recordings are kept.")) return 2;
        if (!WaitUntilClosed(quiet)) return 2;
        string list = Path.Combine(Dir, FileList);
        string self = Path.Combine(Dir, "Uninstall.exe");
        string[] files = File.ReadAllLines(list);
        foreach (string file in files)
        {
            string path = Path.Combine(Dir, file);
            if (!path.Equals(self, StringComparison.OrdinalIgnoreCase)) File.Delete(path);
        }
        File.Delete(list);
        foreach (string folder in Directory.GetDirectories(Dir, "*", SearchOption.AllDirectories)
                     .OrderByDescending(f => f.Length))
            if (!Directory.EnumerateFileSystemEntries(folder).Any()) Directory.Delete(folder);
        File.Delete(Shortcut);
        Registry.CurrentUser.DeleteSubKey(UninstallKey, false);
        if (!quiet) MessageBox.Show(Name + " was removed.", Name);
        // A running program cannot delete itself: a hidden command does it after exit.
        Process.Start(new ProcessStartInfo("cmd.exe",
            "/d /c ping -n 3 127.0.0.1 >nul & del /q \"" + self + "\" & rmdir \"" + Dir + "\"")
            { CreateNoWindow = true, UseShellExecute = false, WorkingDirectory = Path.GetTempPath() });
        return 0;
    }
}
