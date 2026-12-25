import { useState, useEffect, useRef, type ReactNode } from "react";
import {
  LayoutDashboard,
  Library,
  SlidersHorizontal,
  Download,
  HardDrive,
  Monitor,
  Database,
  MonitorPlay,
  Activity,
  Settings,
  Info,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
  Sun,
  Moon,
  Bell,
  ChevronDown,
  Layers,
  Disc3,
  Boxes,
  Wrench,
  CircleCheck,
  Plus,
  Search,
  Ellipsis,
  ArrowUpFromLine,
  Check,
  Play,
  ShieldCheck,
  X,
  ExternalLink,
  FolderOpen,
  FileUp,
  Trash2,
  Pencil,
  Copy,
  ArrowUpDown,
  Menu,
  Usb,
  Terminal,
  Filter,
  Save,
  ChevronRight,
} from "lucide-react";
import { Logo, Threads } from "./Art";
import {
  samples,
  profile,
  defaults,
  inspect,
  download,
  xml,
  parseProfile,
  languages,
  catalog,
  pretty,
  type Profile,
  type Entry,
} from "./model";
const nav = [
  [
    "Workspace",
    ["Dashboard", LayoutDashboard],
    ["Library", Library],
    ["Profiles", SlidersHorizontal],
    ["Downloads", Download],
  ],
  [
    "Device",
    ["Overview", HardDrive],
    ["Boot menu", Monitor],
    ["Persistence", Database],
    ["Boot test", MonitorPlay],
  ],
  ["System", ["Operations", Activity], ["Settings", Settings], ["About", Info]],
] as const;
const modes = [
  ["Multiboot", Layers],
  ["Single Boot", Disc3],
  ["Workspace", Boxes],
  ["USB Tools", Wrench],
] as const;
const devices = ["Kingston DataTraveler", "SanDisk Ultra"];
const themes = ["Dark", "Light", "System"];
function stored<T>(key: string, initial: T): [T, (v: T) => void] {
  const [val, set] = useState<T>(
    () => JSON.parse(localStorage.getItem("bl." + key) ?? "null") ?? initial,
  );
  return [
    val,
    (v: T) => {
      localStorage.setItem("bl." + key, JSON.stringify(v));
      set(v);
    },
  ];
}
function Modal({
  title,
  close,
  children,
}: {
  title: string;
  close: () => void;
  children: ReactNode;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    dialog.current?.showModal();
  }, []);
  return (
    <dialog
      ref={dialog}
      onCancel={close}
      onClick={(e) => {
        if (e.target === dialog.current) close();
      }}
    >
      <section>
        <div className="line">
          <h2>{title}</h2>
          <button className="icon" aria-label="Close" onClick={close}>
            <X />
          </button>
        </div>
        {children}
      </section>
    </dialog>
  );
}
function Select({
  title,
  value,
  choices,
  set,
}: {
  title: string;
  value: string;
  choices: string[];
  set: (s: string) => void;
}) {
  return (
    <label>
      {title}
      <select value={value} onChange={(e) => set(e.target.value)}>
        {choices.map((s) => (
          <option key={s}>{s}</option>
        ))}
      </select>
    </label>
  );
}
function App() {
  const [page, setPage] = useState("Dashboard"),
    [mode, setMode] = useState("Multiboot"),
    [collapsed, collapse] = stored("collapsed", false),
    [mobile, drawer] = useState(false),
    [theme, setTheme] = stored("theme", "Dark"),
    [compact, setCompact] = stored("compact", false);
  const [dev, device] = useState(0),
    [ejected, eject] = useState(false),
    [entries, setEntries] = stored("images", samples),
    [profiles, setProfiles] = stored("profiles", defaults),
    [devicesData, setDevices] = stored("deviceImages", [
      samples.map((x) => x.name),
      ["Ubuntu"],
    ]),
    [volumes, setVolumes] = stored(
      "volumes",
      [8, 0].map((n) =>
        n ? [{ name: "Personal", image: "Ubuntu", size: n }] : [],
      ),
    );
  const [modal, open] = useState(""),
    [item, select] = useState(samples[0]),
    [draft, edit] = useState(defaults[0]),
    [preview, show] = useState(false),
    [query, search] = useState(""),
    [filter, filterBy] = useState("All images"),
    [sort, order] = useState(""),
    [rev, reverse] = useState(false),
    [log, setLog] = stored<string[]>("log", []),
    [notice, tell] = useState(""),
    [error, fail] = useState(""),
    [refresh, spin] = useState(false),
    [refHash, compare] = useState(""),
    [busy, progress] = useState(""),
    abort = useRef<AbortController | null>(null);
  const [boot, setBoot] = stored("boot", {
      theme: "Carbon",
      delay: "10",
      entry: "Windows 11",
    }),
    [firmware, setFirmware] = useState("UEFI"),
    [iso, setISO] = useState(entries[0]?.name ?? ""),
    [layout, partition] = useState("GPT"),
    [fs, fileSystem] = useState("exFAT"),
    [env, setEnv] = useState(""),
    [allocation, allocate] = useState(4),
    [linux, setLinux] = useState("Ubuntu"),
    [bootChoice, choose] = useState(""),
    [bootStep, step] = useState(false);
  const dash = page === "Dashboard",
    lib = page === "Library",
    drive = devices[dev],
    capacity = dev ? 59.6 : 119.2,
    names = devicesData[dev],
    images = entries.filter((i) => names.includes(i.name)),
    containers = volumes[dev],
    imageSize = images.reduce((n, i) => n + i.size, 0),
    volSize = containers.reduce((n, i) => n + i.size, 0),
    free = capacity - imageSize - volSize,
    all = entries.map((i) => i.name),
    linuxNames = images
      .filter((i) => ["ubuntu", "fedora"].includes(i.kind))
      .map((i) => i.name);
  const group = (i: Entry) => profiles.filter((p) => p.image === i.name);
  const close = () => {
    open("");
    fail("");
    compare("");
    show(false);
  };
  const go = (p: string) => {
    close();
    setPage(p);
    drawer(false);
    search("");
    filterBy("All images");
    setMode("Multiboot");
  };
  const record = (s: string) => {
    tell(s);
    setLog([new Date().toLocaleString() + " · " + s, ...log].slice(0, 100));
  };
  useEffect(() => {
    const t = setTimeout(() => tell(""), 3200);
    return () => clearTimeout(t);
  }, [notice]);
  useEffect(() => {
    fail("");
  }, [modal]);
  const update = (arr: string[]) =>
    setDevices(devicesData.map((a, i) => (i === dev ? arr : a)));
  const editProfile = (p: Profile) => {
    edit(p);
    show(false);
    open("Profile editor");
  };
  const add = (i: Entry) => {
    if (ejected || free < i.size)
      return fail("Connect a virtual drive with enough free space.");
    update([...names, i.name]);
    close();
    record("Added " + i.name + " to " + drive);
  };
  const load = async (files: FileList) => {
    if (!files.length || abort.current) return;
    const ac = new AbortController();
    abort.current = ac;
    const list = [...entries],
      next = [...names];
    let left = free;
    try {
      for (const f of Array.from(files)) {
        progress(f.name + " · 0%");
        const i = await inspect(
          f,
          (n) => progress(f.name + " · " + n + "%"),
          ac.signal,
        );
        if (list.some((x) => x.hash === i.hash || x.name === i.name))
          throw Error("Duplicate image or name: " + f.name);
        if (!lib && i.size > left)
          throw Error(
            "Insufficient virtual drive space. Import into Library instead.",
          );
        list.push(i);
        next.push(i.name);
        left -= i.size;
      }
      setEntries(list);
      if (!lib) update(next);
      close();
      record(
        `Imported ${files.length} image(s) into ${lib ? "Library" : drive}`,
      );
    } catch (e) {
      fail(ac.signal.aborted ? "Inspection cancelled" : String(e));
    } finally {
      progress("");
      abort.current = null;
    }
  };
  const refreshDrive = () => {
    spin(true);
    setTimeout(() => {
      spin(false);
      eject(false);
      record("Virtual devices refreshed · 2 available");
    }, 450);
  };
  const visible = (lib ? entries : images)
    .filter(
      (i) =>
        (i.name + " " + i.release)
          .toLowerCase()
          .includes(query.toLowerCase()) &&
        (filter === "All images" ||
          (filter === "Verified"
            ? i.verified
            : filter === "Unverified"
              ? !i.verified
              : filter === "With profiles"
                ? group(i).length
                : filter === "Windows"
                  ? ["win", "ten"].includes(i.kind)
                  : filter === "Linux"
                    ? ["ubuntu", "fedora"].includes(i.kind)
                    : i.kind === "local")),
    )
    .sort(
      (a, b) =>
        (rev ? -1 : 1) *
        (sort === "Name"
          ? a.name.localeCompare(b.name)
          : sort === "Size"
            ? a.size - b.size
            : sort === "Profiles"
              ? group(a).length - group(b).length
              : sort === "Verification"
                ? Number(b.verified) - Number(a.verified)
                : 0),
    );
  const startPreview = () => {
    choose(names.includes(boot.entry) ? boot.entry : names[0]);
    step(false);
    open("Boot menu preview");
  };
  const summary = (
    <div className="device">
      <Threads />
      <img className="drive" src="/drive.webp" alt="" />
      <div className="deviceInfo">
        <div className="flex items-center gap-3">
          <span className="diskIcon">
            <HardDrive />
          </span>
          <div>
            <div className="flex items-center gap-3 flex-wrap">
              <button
                className="deviceTitle"
                onClick={() => open("Select device")}
              >
                {drive}
                <ChevronDown />
              </button>
              <span className="badge">
                <i />
                Connected
              </span>
            </div>
            <div className="details">
              Disk {dev + 3} <b>·</b> {dev ? "F" : "E"}: <b>·</b>{" "}
              {dev ? 64 : 128} GB <b>·</b> USB 3.{dev ? "0" : "2"} <b>·</b>{" "}
              <span className="hidden sm:inline">Removable</span>
            </div>
          </div>
        </div>
        <div className="line usage">
          <span>
            <strong>{pretty(capacity - free)}</strong> used
          </span>
          <span>{pretty(capacity)} total</span>
        </div>
        <div className="meter">
          <div style={{ width: (imageSize / capacity) * 100 + "%" }} />
          <div style={{ width: (volSize / capacity) * 100 + "%" }} />
        </div>
        <div className="legend">
          {["Images", "Persistence", "Free"].map((s, i) => (
            <span key={s}>
              <i />
              {s} <strong>{pretty([imageSize, volSize, free][i])}</strong>
            </span>
          ))}
        </div>
      </div>
    </div>
  );
  const engine = (
    <div className="engine">
      <span>
        Boot engine <strong>Ventoy 1.1.05</strong>
        <em>
          <CircleCheck />
          Ready
        </em>
      </span>
      <span>
        Partition <strong>GPT</strong>
      </span>
      <span>
        Filesystem <strong>exFAT</strong>
      </span>
      <span>
        Firmware <strong>UEFI + BIOS</strong>
      </span>
    </div>
  );
  const table = (
    <>
      <div className="toolbar line">
        <h2>
          {lib ? "All images" : "Boot images"} <small>{visible.length}</small>
        </h2>
        <div className="actions">
          <label className="search">
            <Search />
            <input
              type="search"
              placeholder="Search images..."
              value={query}
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <button
            className={"square " + (filter !== "All images" ? "active" : "")}
            aria-label="Filter images"
            title={filter}
            onClick={() => open("Filter images")}
          >
            <Filter />
          </button>
          <button className="primary" onClick={() => open("Add image")}>
            <Plus />
            Add image
          </button>
        </div>
      </div>
      <div className="table panel">
        <div className="tr th">
          {["Name", "Size", "Profiles", "Verification"].map((s) => (
            <button
              key={s}
              onClick={() => {
                order(s);
                reverse(sort === s ? !rev : false);
              }}
            >
              {s}
              {sort === s ? (
                rev ? (
                  " ↓"
                ) : (
                  " ↑"
                )
              ) : s === "Name" ? (
                <ArrowUpDown />
              ) : null}
            </button>
          ))}
          <span />
        </div>
        {visible.map((i) => (
          <div className="tr" key={i.name}>
            <button
              className="imageName"
              onClick={() => {
                select(i);
                open("Image details");
              }}
            >
              <Logo kind={i.kind} />
              <strong>{i.name}</strong>
              <span>{i.release}</span>
            </button>
            <span>{pretty(i.size)}</span>
            <button
              className="count"
              onClick={() => {
                select(i);
                open("Image profiles");
              }}
            >
              {group(i).length || "—"}
            </button>
            <button
              className={i.verified ? "verified" : "muted"}
              onClick={() => {
                select(i);
                open("Image details");
              }}
            >
              {i.verified ? (
                <>
                  <CircleCheck />
                  Verified
                </>
              ) : (
                "Unverified"
              )}
            </button>
            <button
              className="icon"
              aria-label={"Actions for " + i.name}
              onClick={() => {
                select(i);
                open("Image actions");
              }}
            >
              <Ellipsis />
            </button>
          </div>
        ))}
        {!visible.length && (
          <p className="empty">
            No images found.{" "}
            <button
              onClick={() => {
                search("");
                filterBy("All images");
              }}
            >
              Clear filters
            </button>
          </p>
        )}
      </div>
    </>
  );
  const workspace = (
    <div className="panel box">
      <h2>Persistence environments</h2>
      <p>
        {volSize} GiB allocated · {pretty(free)} available on {drive}
      </p>
      {containers.map((v, i) => (
        <div className="line row" key={i}>
          <strong>
            {v.name} · {v.image}
          </strong>
          <span>{v.size} GiB</span>
          <button
            onClick={() => {
              setEnv(v.name);
              open("Remove environment");
            }}
          >
            <Trash2 />
            Remove
          </button>
        </div>
      ))}
      <button
        className="primary"
        disabled={!linuxNames.length}
        onClick={() => {
          setLinux(linuxNames[0]);
          setEnv("");
          open("New environment");
        }}
      >
        <Plus />
        New environment
      </button>
      {!linuxNames.length && (
        <p>Add Ubuntu or Fedora to this virtual device first.</p>
      )}
    </div>
  );
  const about = (
    <div className="panel box">
      <div className="brand">
        <img src="/assets/brand/bootloom.svg" />
        Bootloom
      </div>
      <h2>One drive. Every setup.</h2>
      <p>0.1.0 Alpha · Interactive web prototype</p>
      <p>
        USB drives, preloaded images and verification states are examples. All
        device changes affect virtual data only. No physical drive is accessed
        and no virtual machine is launched.
      </p>
      <p>
        Imported files are inspected locally. Only metadata, profiles and
        preferences are saved in this browser. No telemetry.
      </p>
    </div>
  );
  const bootPanel = (
    <div className="panel box">
      <h2>
        {page} · {drive}
      </h2>
      {page === "Boot menu" ? (
        <>
          <Select
            title="Menu theme"
            value={boot.theme}
            set={(theme) => setBoot({ ...boot, theme })}
            choices={["Carbon", "Frost", "Terminal"]}
          />
          <Select
            title="Default entry"
            value={names.includes(boot.entry) ? boot.entry : names[0]}
            choices={names}
            set={(entry) => setBoot({ ...boot, entry })}
          />
          <Select
            title="Countdown (seconds)"
            value={boot.delay}
            set={(delay) => setBoot({ ...boot, delay })}
            choices={["0", "5", "10", "15", "30"]}
          />
        </>
      ) : (
        <>
          <Select
            title="Firmware"
            choices={["UEFI", "Legacy BIOS"]}
            value={firmware}
            set={setFirmware}
          />
          <p>
            Preview the menu structure only. QEMU and physical boot testing are
            not available in this browser.
          </p>
        </>
      )}
      <button
        disabled={!names.length}
        className="primary"
        onClick={startPreview}
      >
        <Play />
        Preview boot menu
      </button>
    </div>
  );
  const tools = (
    <div className="panel box">
      <h2>USB Tools</h2>
      {["Overview", "Boot test", "Persistence"].map((p) => (
        <button className="row" key={p} onClick={() => go(p)}>
          {p}
          <ChevronRight />
        </button>
      ))}
      <button className="row" onClick={() => open("Add image")}>
        Inspect image and calculate SHA-256
        <FileUp />
      </button>
      <button className="row" onClick={() => open("Export configuration")}>
        Export device manifest
        <Download />
      </button>
    </div>
  );
  const disconnected = (
    <div className="panel box">
      <h2>Device ejected</h2>
      <p>Refresh to reconnect your virtual drives.</p>
      <button onClick={refreshDrive}>
        <RefreshCw />
        Refresh devices
      </button>
    </div>
  );
  const dashboard = (
    <>
      {summary}
      <div className="tabs">
        {modes.map(([s, I]) => (
          <button
            key={s}
            className={mode === s ? "current" : ""}
            onClick={() => setMode(s)}
          >
            <I />
            {s}
          </button>
        ))}
      </div>
      {mode === "Multiboot" ? (
        <>
          {engine}
          {table}
          <div className="bottom actions">
            <button onClick={() => go("Boot test")}>
              <Play />
              Boot test
            </button>
            <button onClick={() => open("Safe eject")}>
              <ArrowUpFromLine />
              Safe eject
            </button>
            <button
              className="primary"
              onClick={() => open("Export configuration")}
            >
              <Download />
              Export config
            </button>
          </div>
        </>
      ) : mode === "Workspace" ? (
        workspace
      ) : mode === "USB Tools" ? (
        tools
      ) : (
        <div className="panel box">
          <h2>Single Boot</h2>
          <Select title="Source image" value={iso} set={setISO} choices={all} />
          <Select
            title="Partition layout"
            choices={["GPT", "MBR"]}
            value={layout}
            set={partition}
          />
          <Select
            title="Filesystem"
            choices={["exFAT", "NTFS", "FAT32"]}
            value={fs}
            set={fileSystem}
          />
          <button
            className="primary"
            disabled={!all.length}
            onClick={() => open("Single boot plan")}
          >
            Review plan
          </button>
        </div>
      )}
    </>
  );
  const manifest = {
    schema_version: 1,
    device: drive,
    virtual: true,
    images,
    profiles: profiles.filter((p) => names.includes(p.image)),
    persistence: containers,
    boot: {
      ...boot,
      entry: names.includes(boot.entry) ? boot.entry : names[0],
    },
  };
  const profileList = (ps: Profile[]) =>
    ps.map((p) => (
      <button className="row" key={p.id} onClick={() => editProfile(p)}>
        <span>
          {p.name} · {p.image}
        </span>
        <Pencil />
      </button>
    ));
  const primaryPages = [
    "Overview",
    "Persistence",
    "Boot menu",
    "Boot test",
    "Dashboard",
  ];
  const inactive = ejected && primaryPages.includes(page);
  return (
    <div
      className={`app ${theme} ${collapsed ? "collapsed" : ""} ${compact ? "compact" : ""} ${mobile ? "drawer" : ""}`}
    >
      {mobile && <div className="scrim" onClick={() => drawer(false)} />}
      <aside>
        <div className="brand">
          <img src="/assets/brand/bootloom.svg" />
          <span>Bootloom</span>
        </div>
        {nav.map(([heading, ...links]) => (
          <nav key={heading}>
            <h3>{heading}</h3>
            {links.map(([s, I]) => (
              <button
                key={s}
                title={s}
                className={page === s ? "selected" : ""}
                onClick={() => go(s)}
              >
                <I />
                <span>{s}</span>
              </button>
            ))}
          </nav>
        ))}
        <div className="asideEnd">
          <span>
            v0.1.0 <b>ALPHA</b>
          </span>
          <button
            className="icon"
            title="Toggle sidebar"
            onClick={() => collapse(!collapsed)}
          >
            {collapsed ? <PanelLeftOpen /> : <PanelLeftClose />}
          </button>
        </div>
      </aside>
      <main>
        <div className="content">
          <header className="line">
            <div className="actions">
              <button
                className="icon mobile"
                title="Navigation"
                onClick={() => drawer(true)}
              >
                <Menu />
              </button>
              <h1>{page}</h1>
            </div>
            <div className="actions">
              <button className="refresh" onClick={refreshDrive}>
                <RefreshCw className={refresh ? "animate-spin" : ""} />
                <span>Refresh</span>
              </button>
              <div className="divider" />
              <button
                className="icon"
                title="Toggle theme"
                onClick={() => setTheme(theme === "Dark" ? "Light" : "Dark")}
              >
                {theme === "Dark" ? <Sun /> : <Moon />}
              </button>
              <button
                className="icon"
                title="Notifications"
                onClick={() => open("Notifications")}
              >
                <Bell />
              </button>
            </div>
          </header>
          {inactive ? (
            disconnected
          ) : dash ? (
            dashboard
          ) : lib ? (
            table
          ) : page === "Profiles" ? (
            <div className="panel box">
              <div className="line">
                <h2>Installation profiles</h2>
                <div className="actions">
                  <button onClick={() => open("Import profile")}>
                    <FileUp />
                    Import
                  </button>
                  <button
                    className="primary"
                    disabled={!entries.length}
                    onClick={() =>
                      editProfile(profile(entries[0].name, "New profile"))
                    }
                  >
                    <Plus />
                    New profile
                  </button>
                </div>
              </div>
              {profileList(profiles)}
            </div>
          ) : page === "Downloads" ? (
            <div className="panel box">
              <h2>Official download catalog</h2>
              <p>
                Choose an operating system to open its publisher’s download
                page.
              </p>
              {catalog.map(([s, url]) => (
                <a
                  className="row"
                  href={"https://" + url}
                  target="_blank"
                  rel="noreferrer"
                  key={s}
                >
                  {s}
                  <ExternalLink />
                </a>
              ))}
            </div>
          ) : page === "Overview" ? (
            <>
              {summary}
              {engine}
              <div className="panel box">
                <h2>Partition map · Virtual disk {dev + 3}</h2>
                <div className="meter">
                  <div style={{ width: "99%" }} />
                  <div style={{ width: "1%" }} />
                </div>
                <p>BOOTLOOM · exFAT · {capacity} GiB</p>
                <p>VTOYEFI · FAT16 · 32 MiB</p>
                <button onClick={() => open("Select device")}>
                  Change device
                </button>
              </div>
            </>
          ) : page === "Persistence" ? (
            workspace
          ) : page.startsWith("Boot ") ? (
            bootPanel
          ) : page === "Operations" ? (
            <div className="panel box">
              <div className="line">
                <h2>Operation history</h2>
                <button
                  disabled={!log.length}
                  onClick={() => open("Clear history")}
                >
                  Clear history
                </button>
              </div>
              {log.length ? (
                log.map((s, i) => (
                  <p className="row" key={i}>
                    {s}
                  </p>
                ))
              ) : (
                <p>No operations recorded.</p>
              )}
            </div>
          ) : page === "Settings" ? (
            <div className="panel box">
              <h2>Appearance</h2>
              <Select
                title="Theme"
                choices={themes}
                value={theme}
                set={setTheme}
              />
              <label className="check">
                <input
                  type="checkbox"
                  checked={compact}
                  onChange={() => setCompact(!compact)}
                />
                Compact image rows
              </label>
              <h2>Local storage</h2>
              <p>
                Your preferences and virtual device configurations are saved
                automatically in this browser.
              </p>
              <button onClick={() => open("Reset data")}>
                Reset prototype data
              </button>
            </div>
          ) : (
            about
          )}
        </div>
      </main>
      <footer>
        <span>
          <i />
          {ejected ? "Ejected" : "Ready"}
        </span>
        <span>{ejected ? "No device selected" : "No pending changes"}</span>
        <button onClick={() => go("About")}>
          <ShieldCheck />
          Read-only mode
        </button>
        <span>Virtual USB</span>
      </footer>
      {notice && !modal && (
        <div role="status" className="toast">
          <CircleCheck />
          {notice}
        </div>
      )}
      {modal && (
        <Modal
          title={modal}
          close={() => (busy ? abort.current?.abort() : close())}
        >
          {modal === "Select device" && (
            <>
              <p>Virtual removable drives</p>
              {devices.map((s, i) => (
                <button
                  key={s}
                  className="row"
                  onClick={() => {
                    device(i);
                    close();
                    record("Selected " + s);
                  }}
                >
                  <Usb />
                  {s} · {i ? 64 : 128} GB {dev === i && <Check />}
                </button>
              ))}
            </>
          )}
          {modal === "Notifications" && (
            <>
              <p>
                Read-only mode · Virtual USB {ejected ? "ejected" : "connected"}
              </p>
              {log.slice(0, 3).map((s, i) => (
                <p key={i}>{s}</p>
              ))}
              <button onClick={() => go("Operations")}>View operations</button>
            </>
          )}
          {modal === "Filter images" &&
            [
              "All images",
              "Windows",
              "Linux",
              "Verified",
              "Unverified",
              "With profiles",
              "Local files",
            ].map((f) => (
              <button
                key={f}
                className="row"
                onClick={() => {
                  filterBy(f);
                  close();
                }}
              >
                {f}
                {f === filter && <Check />}
              </button>
            ))}
          {modal === "Add image" && (
            <>
              {busy ? (
                <>
                  <p>{busy}</p>
                  <button onClick={() => abort.current?.abort()}>
                    Cancel inspection
                  </button>
                </>
              ) : (
                <>
                  <label
                    className="drop"
                    onDragOver={(e) => e.preventDefault()}
                    onDrop={(e) => {
                      e.preventDefault();
                      load(e.dataTransfer.files);
                    }}
                  >
                    <FolderOpen />
                    Drop images here or browse files
                    <input
                      className="sr-only"
                      type="file"
                      multiple
                      onChange={(e) => e.target.files && load(e.target.files)}
                    />
                  </label>
                  <p>
                    Files stay on your computer. Bootloom reads the header and
                    calculates SHA-256. Only metadata is added to{" "}
                    {lib ? "the library" : drive + " (virtual)"}.
                  </p>
                  {!lib &&
                    entries
                      .filter((i) => !names.includes(i.name))
                      .map((i) => (
                        <button
                          className="row"
                          key={i.name}
                          onClick={() => add(i)}
                        >
                          {i.name} · From library
                          <Plus />
                        </button>
                      ))}
                  <button onClick={() => go("Downloads")}>
                    <Download />
                    Download catalog
                  </button>
                </>
              )}
            </>
          )}
          {modal === "Image actions" && (
            <>
              <h2>{item.name}</h2>
              <button className="row" onClick={() => open("Image details")}>
                Details & verification
                <Info />
              </button>
              <button className="row" onClick={() => open("Image profiles")}>
                Manage profiles
                <SlidersHorizontal />
              </button>
              {!names.includes(item.name) ? (
                <button className="row" onClick={() => add(item)}>
                  Add to {drive}
                  <Plus />
                </button>
              ) : (
                <button
                  className="row danger"
                  onClick={() => open("Remove image")}
                >
                  Remove from device
                  <Trash2 />
                </button>
              )}
            </>
          )}
          {modal === "Image details" && (
            <>
              <h2>
                {item.name} {item.release}
              </h2>
              <p>
                {item.format} ·{" "}
                {item.bytes
                  ? item.bytes.toLocaleString() + " bytes"
                  : pretty(item.size)}{" "}
                {item.volume && " · " + item.volume}
              </p>
              {item.hash ? (
                <>
                  <p>Local SHA-256</p>
                  <pre>{item.hash}</pre>
                  <label>
                    Compare with trusted SHA-256
                    <input
                      value={refHash}
                      onChange={(e) =>
                        compare(e.target.value.trim().toLowerCase())
                      }
                    />
                  </label>
                  <button
                    disabled={!/^[a-f0-9]{64}$/.test(refHash)}
                    onClick={() => {
                      const match = item.hash === refHash;
                      setEntries(
                        entries.map((i) =>
                          i.name === item.name ? { ...i, verified: match } : i,
                        ),
                      );
                      if (!match) return fail("Checksum mismatch");
                      close();
                      record("Checksum matches supplied reference");
                    }}
                  >
                    Compare checksum
                  </button>
                </>
              ) : (
                <p>
                  Sample image ·{" "}
                  {item.verified
                    ? "Verified (example status)"
                    : "No trusted checksum available"}
                  . Add a local file to calculate a real checksum.
                </p>
              )}
              <button onClick={() => open("Image profiles")}>
                Profiles ({group(item).length})
              </button>
            </>
          )}
          {modal === "Image profiles" && (
            <>
              <h2>{item.name}</h2>
              {profileList(group(item))}
              <button
                className="primary"
                onClick={() => editProfile(profile(item.name, "New profile"))}
              >
                <Plus />
                New profile
              </button>
            </>
          )}
          {modal === "Import profile" && (
            <label>
              Bootloom v1 JSON
              <input
                type="file"
                accept=".json"
                onChange={async (e) => {
                  try {
                    const f = e.target.files?.[0];
                    if (!f || f.size > 65536)
                      throw Error("Choose a profile under 64 KiB");
                    const p = parseProfile(await f.text());
                    if (!all.includes(p.image))
                      throw Error(
                        "Add the associated image to your library first",
                      );
                    editProfile(p);
                  } catch (e) {
                    fail(String(e));
                  }
                }}
              />
            </label>
          )}
          {modal === "Profile editor" && (
            <>
              <div className="actions">
                <button
                  onClick={() => show(false)}
                  className={!preview ? "active" : ""}
                >
                  General
                </button>
                <button
                  className={preview ? "active" : ""}
                  onClick={() => show(true)}
                >
                  <Terminal />
                  Preview
                </button>
              </div>
              {preview ? (
                <>
                  <p>Portable profile · Schema v1</p>
                  <pre>{JSON.stringify(draft, null, 2)}</pre>
                  {draft.image.startsWith("Windows") && (
                    <>
                      <p>
                        Partial XML preview · Edition and privacy not compiled
                      </p>
                      <pre>{xml(draft)}</pre>
                    </>
                  )}
                </>
              ) : (
                <>
                  <label>
                    Profile name
                    <input
                      value={draft.name}
                      maxLength={64}
                      onChange={(e) => edit({ ...draft, name: e.target.value })}
                    />
                  </label>
                  <Select
                    title="Image"
                    choices={all}
                    value={draft.image}
                    set={(image) => edit({ ...draft, image })}
                  />
                  <div className="grid grid-cols-2 gap-3">
                    <Select
                      title="Language"
                      choices={languages}
                      value={draft.language}
                      set={(language) => edit({ ...draft, language })}
                    />
                    {draft.image.startsWith("Windows") && (
                      <Select
                        title="Edition"
                        choices={["Default", "Pro", "Home", "Education"]}
                        value={draft.edition}
                        set={(edition) => edit({ ...draft, edition })}
                      />
                    )}
                    <label>
                      Local username
                      <input
                        value={draft.username}
                        maxLength={64}
                        placeholder="Ask during setup"
                        onChange={(e) =>
                          edit({ ...draft, username: e.target.value })
                        }
                      />
                    </label>
                    <Select
                      title="Account type"
                      choices={["Standard user", "Administrator"]}
                      value={draft.account}
                      set={(account) => edit({ ...draft, account })}
                    />
                  </div>
                  {draft.image.startsWith("Windows") && (
                    <label className="check">
                      <input
                        type="checkbox"
                        checked={draft.diagnostics}
                        onChange={() =>
                          edit({ ...draft, diagnostics: !draft.diagnostics })
                        }
                      />
                      Optional diagnostics
                    </label>
                  )}
                  <p>
                    Experimental settings · Compatibility not validated.
                    Password and disk selection remain interactive.
                  </p>
                </>
              )}
              <div className="actions flex-wrap">
                {profiles.some((p) => p.id === draft.id) && (
                  <>
                    <button
                      title="Delete profile"
                      onClick={() => open("Delete profile")}
                    >
                      <Trash2 />
                    </button>
                    <button
                      title="Duplicate"
                      onClick={() =>
                        edit({
                          ...draft,
                          id: profile("").id,
                          name: draft.name + " copy",
                        })
                      }
                    >
                      <Copy />
                    </button>
                  </>
                )}
                <button onClick={() => download(draft.name, draft)}>
                  Export
                </button>
                <button
                  className="primary"
                  disabled={!draft.name.trim()}
                  onClick={() => {
                    if (
                      profiles.some(
                        (p) =>
                          p.id !== draft.id &&
                          p.name === draft.name &&
                          p.image === draft.image,
                      )
                    )
                      return fail("Name already in use for this image");
                    setProfiles([
                      ...profiles.filter((p) => p.id !== draft.id),
                      draft,
                    ]);
                    close();
                    record("Saved " + draft.name);
                  }}
                >
                  <Save />
                  Save profile
                </button>
              </div>
            </>
          )}
          {modal === "New environment" && (
            <>
              <label>
                Environment name
                <input value={env} onChange={(e) => setEnv(e.target.value)} />
              </label>
              <Select
                title="Image"
                choices={linuxNames}
                value={linux}
                set={setLinux}
              />
              <label>
                Virtual allocation (GiB)
                <input
                  type="number"
                  min={1}
                  max={Math.floor(free)}
                  value={allocation}
                  onChange={(e) => allocate(+e.target.value)}
                />
              </label>
              <p>{pretty(free)} free · Compatibility not validated</p>
              <button
                className="primary"
                disabled={
                  !env.trim() ||
                  containers.some((v) => v.name === env) ||
                  !Number.isInteger(allocation) ||
                  allocation < 1 ||
                  allocation > free
                }
                onClick={() => {
                  setVolumes(
                    volumes.map((a, i) =>
                      i === dev
                        ? [...a, { name: env, image: linux, size: allocation }]
                        : a,
                    ),
                  );
                  close();
                  record("Created " + env);
                }}
              >
                Create environment
              </button>
            </>
          )}
          {modal === "Boot menu preview" && (
            <>
              <p>
                {firmware} · {boot.delay}s timeout · Approximation only
              </p>
              <div className={"boot " + boot.theme}>
                <h3>BOOTLOOM</h3>
                {!bootStep ? (
                  names.map((n) => (
                    <button
                      className={"row " + (n === bootChoice ? "active" : "")}
                      key={n}
                      onClick={() => {
                        choose(n);
                        step(true);
                      }}
                    >
                      {n}
                    </button>
                  ))
                ) : (
                  <>
                    <strong>{bootChoice}</strong>
                    {[
                      "Standard",
                      ...profiles
                        .filter((p) => p.image === bootChoice)
                        .map((p) => p.name),
                      ...containers
                        .filter((v) => v.image === bootChoice)
                        .map((v) => v.name + " · Persistent"),
                    ].map((n, i) => (
                      <button
                        key={i}
                        className="row"
                        onClick={() => {
                          close();
                          record(
                            "Preview selection: " + bootChoice + " · " + n,
                          );
                        }}
                      >
                        {n}
                      </button>
                    ))}
                    <button onClick={() => step(false)}>Back</button>
                  </>
                )}
              </div>
            </>
          )}
          {modal === "Export configuration" && (
            <>
              <p>
                {drive} · {images.length} images · {manifest.profiles.length}{" "}
                profiles
              </p>
              <p>
                Download a JSON manifest of the virtual device. This does not
                copy files or modify a physical drive.
              </p>
              <button
                className="primary"
                onClick={() => {
                  download("bootloom-manifest", manifest);
                  close();
                  record("Exported device manifest");
                }}
              >
                <Download />
                Export JSON
              </button>
            </>
          )}
          {modal === "Single boot plan" && (
            <>
              <p>
                {drive} · {iso}
              </p>
              <p>
                {layout} · {fs} · {layout === "GPT" ? "UEFI" : "BIOS"}
              </p>
              <p>
                A real write would erase this device. This unvalidated plan is
                for review only.
              </p>
              <button
                onClick={() =>
                  download("single-boot-plan", {
                    schema_version: 1,
                    drive,
                    iso,
                    layout,
                    fs,
                  })
                }
              >
                Export plan
              </button>
            </>
          )}
          {[
            "Safe eject",
            "Delete profile",
            "Remove image",
            "Remove environment",
            "Clear history",
            "Reset data",
          ].includes(modal) && (
            <>
              <p>
                {modal === "Safe eject"
                  ? `Disconnect ${drive} from this virtual session?`
                  : modal === "Delete profile"
                    ? `Delete ${draft.name} from ${draft.image}?`
                    : modal === "Remove image"
                      ? `Remove ${item.name} from ${drive}? The library image and profiles will be kept.`
                      : modal === "Remove environment"
                        ? `Remove ${env} from this virtual device?`
                        : modal === "Clear history"
                          ? "Delete all operation records?"
                          : "Remove all locally saved metadata, profiles and settings?"}
              </p>
              {modal === "Remove image" &&
              containers.some((v) => v.image === item.name) ? (
                <button onClick={() => go("Persistence")}>
                  Remove linked persistence first
                </button>
              ) : (
                <div className="actions">
                  <button onClick={close}>Cancel</button>
                  <button
                    className={modal === "Safe eject" ? "primary" : "danger"}
                    onClick={() => {
                      if (modal === "Reset data") {
                        Object.keys(localStorage)
                          .filter((k) => k.startsWith("bl."))
                          .forEach((k) => localStorage.removeItem(k));
                        location.reload();
                        return;
                      }
                      if (modal === "Safe eject") eject(true);
                      if (modal === "Delete profile")
                        setProfiles(profiles.filter((p) => p.id !== draft.id));
                      if (modal === "Remove image")
                        update(names.filter((n) => n !== item.name));
                      if (modal === "Remove environment")
                        setVolumes(
                          volumes.map((a, i) =>
                            i === dev ? a.filter((v) => v.name !== env) : a,
                          ),
                        );
                      if (modal === "Clear history") setLog([]);
                      else record(modal + " · Completed");
                      close();
                    }}
                  >
                    {modal}
                  </button>
                </div>
              )}
            </>
          )}
          {error && (
            <p className="danger" role="alert">
              {error}
            </p>
          )}
        </Modal>
      )}
    </div>
  );
}
export default App;
