import { useEffect, useMemo, useState } from "react";

type Rule = { id: string; name: string; detail: string; group: string; enabled: boolean };
const initialRules: Rule[] = [
  { id: "instagram-feed", name: "Instagram Feed", detail: "Keep Direct messages and Stories available", group: "Social", enabled: true },
  { id: "instagram-explore", name: "Explore & Reels", detail: "Hide discovery and short-video entry points", group: "Social", enabled: true },
  { id: "youtube-shorts", name: "YouTube Shorts", detail: "Keep standard videos and search available", group: "Video", enabled: true },
  { id: "site-blocks", name: "Distracting websites", detail: "Apply your local domain list and schedule", group: "Web", enabled: false },
];

export default function App() {
  const [rules, setRules] = useState<Rule[]>(() => {
    try { return JSON.parse(localStorage.getItem("focusforge.rules") || "null") || initialRules; }
    catch { return initialRules; }
  });
  const [running, setRunning] = useState(false);
  const [minutes, setMinutes] = useState(45);
  const [platform, setPlatform] = useState("This device");
  const [activeTab, setActiveTab] = useState("Overview");

  useEffect(() => { localStorage.setItem("focusforge.rules", JSON.stringify(rules)); }, [rules]);
  const enabledCount = useMemo(() => rules.filter((r) => r.enabled).length, [rules]);
  const toggleRule = (id: string) => setRules((current) => current.map((r) => r.id === id ? { ...r, enabled: !r.enabled } : r));

  return <div className="shell">
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">F</div><div><strong>FOCUSFORGE</strong><small>Make attention yours</small></div></div>
      <div className="device-pill"><span className="dot"/> {platform}</div>
      <nav>{["Overview", "Focus rules", "Schedules", "Insights", "Settings"].map((item) =>
        <button key={item} className={activeTab === item ? "nav-item active" : "nav-item"} onClick={() => setActiveTab(item)}>{item}</button>)}</nav>
      <div className="sidebar-foot"><div className="avatar">✦</div><div><b>Local profile</b><small>Private · On this device</small></div></div>
    </aside>
    <main className="main">
      <header className="topbar"><div><span className="eyebrow">YOUR ATTENTION, YOUR RULES</span><h1>{activeTab}</h1></div><select value={platform} onChange={(e) => setPlatform(e.target.value)}><option>This device</option><option>Android phone</option><option>Android tablet</option><option>macOS</option><option>Windows</option><option>Linux</option></select></header>
      <section className="hero glass">
        <div className="hero-copy"><span className="eyebrow light">FOCUS MODE</span><h2>Less scroll.<br/><em>More life.</em></h2><p>Protect the time you meant to spend on what matters.</p>
          <div className="session-controls"><select value={minutes} onChange={(e) => setMinutes(Number(e.target.value))}><option value={25}>25 minutes</option><option value={45}>45 minutes</option><option value={60}>60 minutes</option><option value={90}>90 minutes</option></select><button className="start-button" onClick={() => setRunning((v) => !v)}>{running ? "End session" : "Start focus session"} <span>↗</span></button></div>
          <small className="session-note">{running ? `Demo session active · ${minutes} min selected` : "You can always use the emergency pause."}</small>
        </div>
        <div className="orb-wrap"><div className="orb orb-one"/><div className="orb orb-two"/><div className="orb-core"><span>✦</span><b>{running ? "FOCUS" : "READY"}</b></div></div>
      </section>
      <section className="stats"><div className="stat-card glass"><span className="stat-icon mint">◷</span><small>Rules enabled</small><strong>{enabledCount}<i> / {rules.length}</i></strong><span className="stat-caption">Across selected services</span></div><div className="stat-card glass"><span className="stat-icon peach">✧</span><small>Focus streak</small><strong>0 <i>days</i></strong><span className="stat-caption">Connect local session history</span></div><div className="stat-card glass"><span className="stat-icon lilac">⌁</span><small>Privacy</small><strong>100% <i>local</i></strong><span className="stat-caption">No account or analytics</span></div></section>
      <section className="rules-section"><div className="section-heading"><div><span className="eyebrow">YOUR BOUNDARIES</span><h3>Focus rules</h3></div><button className="text-button" onClick={() => setRules(initialRules)}>Reset demo</button></div>
        <div className="rule-list">{rules.map((rule) => <article className="rule-card glass" key={rule.id}><div className="rule-icon">{rule.group === "Video" ? "▶" : rule.group === "Web" ? "◎" : "◈"}</div><div className="rule-copy"><b>{rule.name}</b><small>{rule.detail}</small></div><button aria-label={`Toggle ${rule.name}`} className={rule.enabled ? "switch on" : "switch"} onClick={() => toggleRule(rule.id)}><span/></button></article>)}</div>
      </section>
      <footer className="footer-note"><span>✦</span> Dashboard starter · Enforcement adapters are still in development. <a href="https://github.com" target="_blank" rel="noreferrer">Project docs</a></footer>
    </main>
  </div>;
}
