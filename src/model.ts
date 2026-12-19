import { createSHA256 } from "hash-wasm";
export type Entry = {
  name: string;
  release: string;
  size: number;
  verified: boolean;
  kind: string;
  format: string;
  hash?: string;
  bytes?: number;
  volume?: string;
};
export const samples: Entry[] = [
  "Windows 11",
  "Windows 10",
  "Ubuntu",
  "Fedora Workstation",
  "SystemRescue",
].map((name, i) => ({
  name,
  release: ["24H2", "22H2", "24.04 LTS", "41", "11.03"][i],
  size: [6.7, 5.5, 5.8, 2.3, 1.1][i],
  verified: i !== 3,
  kind: ["win", "ten", "ubuntu", "fedora", "rescue"][i],
  format: "ISO 9660",
}));
export const profile = (image: string, name = "Personal") => ({
  schema_version: 1,
  id: crypto.randomUUID?.() ?? String(Math.random()),
  image,
  name,
  username: "",
  language: "en-US",
  edition: "Default",
  account: "Standard user",
  diagnostics: false,
});
export type Profile = ReturnType<typeof profile>;
export const defaults = samples.flatMap((e, i) =>
  ["Personal", "Work", "Development"]
    .slice(0, [3, 2, 2, 1, 0][i])
    .map((n) => profile(e.name, n)),
);
export function parseProfile(s: string) {
  const p = JSON.parse(s);
  const out = profile("");
  if (
    !p ||
    p.schema_version !== 1 ||
    Object.keys(out).some(
      (k) =>
        typeof p[k] !== typeof out[k as keyof Profile] ||
        String(p[k]).length > 255,
    ) ||
    !p.name.trim() ||
    !p.image ||
    !["Default", "Pro", "Home", "Education"].includes(p.edition) ||
    !["Standard user", "Administrator"].includes(p.account) ||
    !languages.includes(p.language)
  )
    throw Error("Invalid Bootloom v1 profile");
  return {
    ...out,
    name: p.name,
    image: p.image,
    edition: p.edition,
    language: p.language,
    username: p.username,
    account: p.account,
    diagnostics: p.diagnostics,
  };
}
export const languages = ["en-US", "en-GB", "de-DE", "fr-FR", "es-ES", "ja-JP"];
export function download(name: string, data: unknown) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([JSON.stringify(data, null, 2)], { type: "application/json" }),
  );
  a.download = name + ".json";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
export function xml(p: Profile) {
  const esc = (s: string) =>
    s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  return `<!-- Experimental OOBE fragment only. Not for deployment. -->\n<settings pass="oobeSystem">\n  <component name="Microsoft-Windows-International-Core">\n    <UILanguage>${p.language}</UILanguage>\n  </component>${p.username ? `\n  <component name="Microsoft-Windows-Shell-Setup">\n    <UserAccounts><LocalAccounts>\n      <LocalAccount>\n        <Name>${esc(p.username)}</Name>\n        <Group>${p.account === "Administrator" ? "Administrators" : "Users"}</Group>\n      </LocalAccount>\n    </LocalAccounts></UserAccounts>\n  </component>` : ""}\n</settings>`;
}
export async function inspect(
  file: File,
  progress: (n: number) => void,
  signal: AbortSignal,
): Promise<Entry> {
  if (!file.size) throw Error("File is empty");
  const data = new Uint8Array(await file.slice(0, 131072).arrayBuffer());
  const text = new TextDecoder("ascii").decode(data);
  let format = "Unknown",
    volume = "";
  for (let i = 32768; i < data.length; i += 2048) {
    const id = text.slice(i + 1, i + 6);
    if (id === "CD001" && data[i] === 1) {
      format = "ISO 9660";
      volume = text
        .slice(i + 40, i + 72)
        .replace(/\0/g, "")
        .trim();
    }
    if (/^NSR0[23]$/.test(id)) format = "UDF";
  }
  if (text.startsWith("MSWIM")) format = "Windows Imaging Format";
  if (text.startsWith("PK\x03\x04")) format = "ZIP";
  if (data[0] === 31 && data[1] === 139) format = "Gzip";
  const h = await createSHA256();
  h.init();
  let last = 0;
  for (let offset = 0; offset < file.size;) {
    signal.throwIfAborted();
    const chunk = new Uint8Array(
      await file.slice(offset, offset + 2097152).arrayBuffer(),
    );
    h.update(chunk);
    offset += chunk.length;
    if (performance.now() - last > 100) {
      progress(Math.floor((offset / file.size) * 100));
      last = performance.now();
    }
  }
  signal.throwIfAborted();
  return {
    name: file.name,
    release: "",
    size: file.size / 2 ** 30,
    bytes: file.size,
    verified: false,
    kind: "local",
    format,
    volume,
    hash: h.digest("hex"),
  };
}
export const catalog = [
  ["Windows 11", "www.microsoft.com/software-download/windows11"],
  ["Windows 10", "www.microsoft.com/software-download/windows10"],
  ["Ubuntu", "ubuntu.com/download/desktop"],
  ["Fedora Workstation", "fedoraproject.org/workstation/download/"],
  ["Debian", "www.debian.org/distrib/"],
  ["Linux Mint", "linuxmint.com/download.php"],
  ["Arch Linux", "archlinux.org/download/"],
  ["SystemRescue", "www.system-rescue.org/Download/"],
  ["Clonezilla", "clonezilla.org/downloads.php"],
];
export function pretty(n: number) {
  return n > 0 && n < 0.05
    ? (n * 1024).toFixed(2) + " MiB"
    : n.toFixed(1) + " GiB";
}
