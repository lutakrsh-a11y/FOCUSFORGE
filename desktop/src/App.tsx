import { useEffect, useMemo, useState } from "react";

type TargetType =
  | { type: "Domain"; value: string }
  | { type: "UrlPrefix"; value: { host: string; path_prefix: string } }
  | { type: "AppPackage"; value: string };

type PolicyRule = {
  id: string;
  label: string;
  target: TargetType;
  group: "Social" | "Video" | "Web" | "Apps";
  enabled: boolean;
};

const initialRules: PolicyRule[] = [
  {
    id: "ig-explore",
    label: "Instagram Explore",
    target: { type: "UrlPrefix", value: { host: "instagram.com", path_prefix: "/explore" } },
    group: "Social",
    enabled: true,
  },
  {
    id: "ig-reels",
    label: "Instagram Reels",
    target: { type: "UrlPrefix", value: { host: "instagram.com", path_prefix: "/reels" } },
    group: "Social",
    enabled: true,
  },
  {
    id: "ig-reel-item",
    label: "Instagram single Reel",
    target: { type: "UrlPrefix", value: { host: "instagram.com", path_prefix: "/reel/" } },
    group: "Social",
    enabled: true,
  },
  {
    id: "yt-shorts",
    label: "YouTube Shorts",
    target: { type: "UrlPrefix", value: { host: "youtube.com", path_prefix: "/shorts" } },
    group: "Video",
    enabled: true,
  },
  {
    id: "tiktok-domain",
    label: "TikTok (domain)",
    target: { type: "Domain", value: "tiktok.com" },
    group: "Web",
    enabled: false,
  },
  {
    id: "android-tiktok",
    label: "TikTok Android App",
    target: { type: "AppPackage", value: "com.zhiliaoapp.musically" },
    group: "Apps",
    enabled: false,
  },
];

function normalizeHost(input: string): string {
  return input.trim().replace(/^\.+|\.+$/g, "").toLowerCase().split(":")[0].replace(/^www\./, "");
}

function parseUrlParts(raw: string): { host: string; path: string } | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  const noScheme = trimmed.includes("://") ? trimmed.split("://", 2)[1] : trimmed;
  const slash = noScheme.indexOf("/");
  const authority = slash >= 0 ? noScheme.slice(0, slash) : noScheme;
  const pathPart = slash >= 0 ? noScheme.slice(slash) : "/";
  const host = normalizeHost(authority.split("@").pop() || "");
  if (!host) return null;
  const path = pathPart.split("?")[0].split("#")[0] || "/";
  return { host, path: path.startsWith("/") ? path : `/${path}` };
}

function hostMatches(actual: string, target: string): boolean {
  const a = normalizeHost(actual);
  const t = normalizeHost(target);
  return a === t || a.endsWith(`.${t}`);
}

function describeTarget(target: TargetType): string {
  if (target.type === "Domain") return `Domain: ${target.value}`;
  if (target.type === "UrlPrefix") return `${target.value.host}${target.value.path_prefix}*`;
  return `App: ${target.value}`;
}

export default function App() {
  const [rules, setRules] = useState<PolicyRule[]>(() => {
    try {
      return JSON.parse(localStorage.getItem("focusforge.policy.v1") || "null") || initialRules;
    } catch {
      return initialRules;
    }
  });
  const [masterEnabled, setMasterEnabled] = useState(true);
  const [running, setRunning] = useState(false);
  const [minutes, setMinutes] = useState(45);
  const [secondsLeft, setSecondsLeft] = useState(45 * 60);
  const [platform, setPlatform] = useState("This device");
  const [activeTab, setActiveTab] = useState("Overview");
  const [newDomain, setNewDomain] = useState("");
  const [testUrl, setTestUrl] = useState("https://www.instagram.com/reels/abc123");
  const [exportNote, setExportNote] = useState("");

  useEffect(() => {
    localStorage.setItem("focusforge.policy.v1", JSON.stringify(rules));
  }, [rules]);

  useEffect(() => {
    if (!running) {
      setSecondsLeft(minutes * 60);
      return;
    }
    const timer = window.setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          setRunning(false);
          return minutes * 60;
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(timer);
  }, [running, minutes]);

  const enabledCount = useMemo(() => rules.filter((r) => r.enabled).length, [rules]);
  const toggleRule = (id: string) =>
    setRules((cur) => cur.map((r) => (r.id === id ? { ...r, enabled: !r.enabled } : r)));

  const addDomainRule = () => {
    const clean = normalizeHost(newDomain);
    if (!clean) return;
    const id = `domain-${clean.replace(/[^a-z0-9]+/g, "-")}`;
    if (rules.some((r) => r.id === id)) return;
    setRules((cur) => [
      ...cur,
      { id, label: clean, target: { type: "Domain", value: clean }, group: "Web", enabled: true },
    ]);
    setNewDomain("");
  };

  const evalResult = useMemo(() => {
    if (!masterEnabled) return { blocked: false, reason: "Master shield is paused" };
    const parts = parseUrlParts(testUrl);
    if (!parts) return { blocked: false, reason: "Enter a valid URL to test" };
    const hits = rules.filter((r) => {
      if (!r.enabled) return false;
      if (r.target.type === "Domain") return hostMatches(parts.host, r.target.value);
      if (r.target.type === "UrlPrefix") {
        return hostMatches(parts.host, r.target.value.host) && parts.path.startsWith(r.target.value.path_prefix);
      }
      return false;
    });
    if (hits.length === 0) return { blocked: false, reason: `Allowed: ${parts.host}${parts.path}` };
    return { blocked: true, reason: `Blocked by: ${hits.map((h) => h.id).join(", ")}` };
  }, [masterEnabled, rules, testUrl]);

  const hostsPreview = useMemo(() => {
    const lines = [
      "# BEGIN FOCUSFORGE",
      "# Remove this section anytime to restore defaults.",
    ];
    if (masterEnabled) {
      rules
        .filter((r) => r.enabled && r.target.type === "Domain")
        .forEach((r) => {
          const d = normalizeHost((r.target as { type: "Domain"; value: string }).value);
          lines.push(`0.0.0.0 ${d}`);
          lines.push(`0.0.0.0 www.${d}`);
        });
    }
    lines.push("# END FOCUSFORGE");
    return lines.join("\n");
  }, [masterEnabled, rules]);

  const downloadFile = (filename: string, content: string, mime = "text/plain") => {
    const blob = new Blob([content], { type: mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
    setExportNote(`Exported ${filename}`);
  };

  const exportPolicyJson = () => {
    const bundle = {
      schema_version: 1,
      master_enabled: masterEnabled,
      rules: rules.map((r) => ({
        id: r.id,
        label: r.label,
        target: r.target,
        enabled: r.enabled,
        schedule: null,
      })),
    };
    downloadFile("focusforge-policy.json", JSON.stringify(bundle, null, 2), "application/json");
  };

  const mm = String(Math.floor(secondsLeft / 60)).padStart(2, "0");
  const ss = String(secondsLeft % 60).padStart(2, "0");

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">F</div>
          <div>
            <strong>FOCUSFORGE</strong>
            <small>Make attention yours</small>
          </div>
        </div>
        <div className="device-pill">
          <span className="dot" /> {platform}
        </div>
        <nav>
          {["Overview", "Focus rules", "Rule tester", "Export", "Settings"].map((item) => (
            <button
              key={item}
              className={activeTab === item ? "nav-item active" : "nav-item"}
              onClick={() => setActiveTab(item)}
            >
              {item}
            </button>
          ))}
        </nav>
        <div className="sidebar-foot">
          <div className="avatar">✦</div>
          <div>
            <b>Local profile</b>
            <small>Private · On this device</small>
          </div>
        </div>
      </aside>

      <main className="main">
        <header className="topbar">
          <div>
            <span className="eyebrow">YOUR ATTENTION, YOUR RULES</span>
            <h1>{activeTab}</h1>
          </div>
          <select value={platform} onChange={(e) => setPlatform(e.target.value)}>
            <option>This device</option>
            <option>Android phone</option>
            <option>Android tablet</option>
            <option>macOS</option>
            <option>Windows</option>
            <option>Linux</option>
          </select>
        </header>

        {activeTab === "Overview" && (
          <>
            <section className="hero glass">
              <div className="hero-copy">
                <span className="eyebrow light">{running ? "SESSION ACTIVE" : "FOCUS MODE"}</span>
                <h2>
                  Less scroll.
                  <br />
                  <em>More life.</em>
                </h2>
                <p>One shared policy schema across Android, browser extension, macOS, Windows, and Linux.</p>
                <div className="session-controls">
                  <select
                    value={minutes}
                    disabled={running}
                    onChange={(e) => setMinutes(Number(e.target.value))}
                  >
                    <option value={25}>25 minutes</option>
                    <option value={45}>45 minutes</option>
                    <option value={60}>60 minutes</option>
                    <option value={90}>90 minutes</option>
                  </select>
                  <button className="start-button" onClick={() => setRunning((v) => !v)}>
                    {running ? "Pause session" : "Start focus session"} <span>↗</span>
                  </button>
                </div>
                <small className="session-note">
                  {running ? `Time left: ${mm}:${ss} · Emergency pause always available` : "Local-first timer · Zero telemetry"}
                </small>
              </div>
              <div className="orb-wrap">
                <div className="orb orb-one" />
                <div className="orb orb-two" />
                <div className="orb-core">
                  <span>{running ? `${mm}:${ss}` : "✦"}</span>
                  <b>{running ? "FOCUS" : "READY"}</b>
                </div>
              </div>
            </section>

            <section className="stats">
              <div className="stat-card glass">
                <span className="stat-icon mint">◷</span>
                <small>Rules enabled</small>
                <strong>
                  {enabledCount}
                  <i> / {rules.length}</i>
                </strong>
                <span className="stat-caption">Synced to policy JSON export</span>
              </div>
              <div className="stat-card glass">
                <span className="stat-icon peach">✧</span>
                <small>Master shield</small>
                <strong>{masterEnabled ? "ON" : "PAUSED"}</strong>
                <span className="stat-caption">Reversible anytime</span>
              </div>
              <div className="stat-card glass">
                <span className="stat-icon lilac">⌁</span>
                <small>Privacy</small>
                <strong>
                  100% <i>local</i>
                </strong>
                <span className="stat-caption">No account or analytics</span>
              </div>
            </section>
          </>
        )}

        {(activeTab === "Overview" || activeTab === "Focus rules") && (
          <section className="rules-section">
            <div className="section-heading">
              <div>
                <span className="eyebrow">YOUR BOUNDARIES</span>
                <h3>Focus rules</h3>
              </div>
              <button className="text-button" onClick={() => setRules(initialRules)}>
                Reset defaults
              </button>
            </div>
            <div style={{ display: "flex", gap: 10, marginBottom: 12 }}>
              <input
                value={newDomain}
                onChange={(e) => setNewDomain(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && addDomainRule()}
                placeholder="Add domain to block (e.g. reddit.com)"
                style={{ flex: 1, padding: "10px 14px", borderRadius: 12, border: "1px solid #d5daf2" }}
              />
              <button className="start-button" onClick={addDomainRule}>
                Add domain
              </button>
            </div>
            <div className="rule-list">
              {rules.map((rule) => (
                <article className="rule-card glass" key={rule.id}>
                  <div className="rule-icon">
                    {rule.group === "Video" ? "▶" : rule.group === "Web" ? "◎" : rule.group === "Apps" ? "⬡" : "◈"}
                  </div>
                  <div className="rule-copy">
                    <b>{rule.label}</b>
                    <small>{describeTarget(rule.target)}</small>
                  </div>
                  <button
                    aria-label={`Toggle ${rule.label}`}
                    className={rule.enabled ? "switch on" : "switch"}
                    onClick={() => toggleRule(rule.id)}
                  >
                    <span />
                  </button>
                </article>
              ))}
            </div>
          </section>
        )}

        {activeTab === "Rule tester" && (
          <section className="rule-card glass" style={{ display: "block", padding: 24 }}>
            <span className="eyebrow">LIVE POLICY SIMULATOR</span>
            <h3 style={{ marginTop: 6 }}>Test URL against active rules</h3>
            <p style={{ opacity: 0.78, fontSize: 13 }}>
              Verify that Instagram DMs/Stories and YouTube regular videos remain allowed while Reels/Explore/Shorts are blocked.
            </p>
            <input
              value={testUrl}
              onChange={(e) => setTestUrl(e.target.value)}
              style={{ width: "100%", padding: "12px 14px", borderRadius: 12, border: "1px solid #d5daf2", margin: "10px 0 14px" }}
            />
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginBottom: 16 }}>
              {[
                "https://www.instagram.com/reels/abc123",
                "https://www.instagram.com/direct/inbox/",
                "https://www.instagram.com/stories/friend/1/",
                "https://www.youtube.com/shorts/xyz",
                "https://www.youtube.com/watch?v=xyz",
              ].map((sample) => (
                <button key={sample} className="text-button" onClick={() => setTestUrl(sample)}>
                  {sample.replace("https://www.", "")}
                </button>
              ))}
            </div>
            <div
              style={{
                padding: 16,
                borderRadius: 14,
                fontWeight: 700,
                background: evalResult.blocked ? "rgba(217,70,90,0.12)" : "rgba(24,181,155,0.14)",
                color: evalResult.blocked ? "#b91c1c" : "#047857",
              }}
            >
              {evalResult.blocked ? "BLOCK — " : "ALLOW — "}
              {evalResult.reason}
            </div>
          </section>
        )}

        {activeTab === "Export" && (
          <section className="rule-card glass" style={{ display: "block", padding: 24 }}>
            <span className="eyebrow">SHARED ARTIFACTS</span>
            <h3 style={{ marginTop: 6 }}>Export policy &amp; reversible hosts snippet</h3>
            <p style={{ opacity: 0.78, fontSize: 13 }}>
              Use <code>focusforge-policy.json</code> with <code>focusforge-cli</code> or import the reversible hosts block with the adapters in <code>adapters/</code>.
            </p>
            <div style={{ display: "flex", gap: 10, margin: "14px 0" }}>
              <button className="start-button" onClick={exportPolicyJson}>
                Download policy.json
              </button>
              <button
                className="text-button"
                onClick={() => downloadFile("focusforge-hosts.txt", hostsPreview)}
              >
                Download hosts snippet
              </button>
            </div>
            {exportNote && <small style={{ color: "#047857", fontWeight: 600 }}>{exportNote}</small>}
            <pre
              style={{
                marginTop: 12,
                padding: 14,
                borderRadius: 14,
                background: "#161a30",
                color: "#d9e1ff",
                fontSize: 12,
                overflowX: "auto",
              }}
            >
              {hostsPreview}
            </pre>
          </section>
        )}

        {activeTab === "Settings" && (
          <section className="rule-card glass" style={{ display: "block", padding: 24 }}>
            <span className="eyebrow">SAFETY &amp; RECOVERY</span>
            <h3 style={{ marginTop: 6 }}>Master control &amp; owner recovery</h3>
            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginTop: 14 }}>
              <div>
                <b>Master shield enabled</b>
                <br />
                <small>Toggle off immediately pauses all rules in this dashboard.</small>
              </div>
              <button
                className={masterEnabled ? "switch on" : "switch"}
                onClick={() => setMasterEnabled((v) => !v)}
              >
                <span />
              </button>
            </div>
            <p style={{ opacity: 0.78, fontSize: 12, marginTop: 18 }}>
              FOCUSFORGE never hides OS Settings, never installs silent kernel drivers, and includes reversible <code>--remove</code> recovery commands in every native adapter script.
            </p>
          </section>
        )}

        <footer className="footer-note">
          <span>✦</span> FOCUSFORGE v0.2 · Local-first policy engine, CLI, Android dashboard, and browser extension.
        </footer>
      </main>
    </div>
  );
}
