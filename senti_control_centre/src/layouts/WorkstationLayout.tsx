import { useState, useEffect } from 'react';
import { Outlet, NavLink, useLocation } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { useAdminWebSocket } from '../hooks/useWebSocket';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';
import { adminApi, api } from '../lib/api';
import { getRoleByKey } from '../lib/roles';
import { ROLE_CATEGORY_NAV_GROUPS } from '../lib/widgetRegistry';
import { AccessDeniedPage } from '../components/PermissionGuard';
import { CommandPalette } from '../components/CommandPalette';
import { WorkInboxBell } from '../components/WorkInboxBell';
import { ToastStack } from '../components/common/ToastStack';
import { AttentionStrip } from '../components/AttentionStrip';
import { RouteErrorBoundary } from '../components/common/RouteErrorBoundary';

const STYLE = `
  *{margin:0;padding:0;box-sizing:border-box}
  body{font-family:"Inter",sans-serif;background:var(--bg-primary);color:var(--text-secondary);min-height:100vh}
  .shell{display:grid;grid-template-columns:220px 1fr;height:100vh;overflow:hidden}
  .sidebar{background:var(--bg-secondary);border-right:1px solid var(--border-color);display:flex;flex-direction:column;overflow:hidden}
  .main-area{display:flex;flex-direction:column;overflow:hidden}
  .topbar{background:var(--bg-secondary);border-bottom:1px solid var(--border-color);padding:0 24px;height:48px;display:flex;align-items:center;justify-content:space-between;flex-shrink:0}
  .content-scroll{flex:1;overflow-y:auto;padding:24px 28px;background:var(--bg-primary)}
  .sb-brand{padding:14px 14px 10px;border-bottom:1px solid var(--border-color);flex-shrink:0}
  .sb-logo{font-family:"Syne",sans-serif;font-size:16px;font-weight:800;color:var(--text-primary)}
  .sb-tag{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:var(--accent-amber-text);margin-top:1px}
  .sb-role-tag{font-size:8px;font-weight:600;background:rgba(59,127,255,0.15);color:var(--accent-blue-text);border:1px solid rgba(59,127,255,0.25);padding:1px 4px;border-radius:3px;display:inline-block;margin-top:4px;text-transform:uppercase}
  .sb-nav{flex:1;overflow-y:auto;padding:6px 5px}
  .sb-nav::-webkit-scrollbar{width:3px}
  .sb-nav::-webkit-scrollbar-thumb{background:var(--border-color);border-radius:2px}
  .nav-section-label{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:var(--text-muted);padding:8px 8px 3px;user-select:none}
  .nav-item{display:flex;align-items:center;gap:7px;padding:5px 8px;border-radius:6px;cursor:pointer;font-size:11px;font-weight:500;color:var(--text-secondary);margin-bottom:1px;transition:all .12s;text-decoration:none;white-space:nowrap}
  .nav-item:hover{background:var(--bg-hover);color:var(--text-primary)}
  .nav-item.active{background:var(--bg-active);color:var(--accent-blue-text);font-weight:700}
  .nav-icon{width:14px;display:flex;align-items:center;justify-content:center;font-size:11px;flex-shrink:0}
  .sb-footer{padding:10px 14px;border-top:1px solid var(--border-color);flex-shrink:0}
  .notif-bell{position:relative;cursor:pointer;background:none;border:none;color:var(--text-secondary);font-size:16px;padding:4px}
  .notif-badge{position:absolute;top:0;right:0;width:14px;height:14px;border-radius:50%;background:#FF3858;color:var(--ink-on-accent);font-size:8px;font-weight:700;display:flex;align-items:center;justify-content:center}
  @keyframes pulse{0%,100%{opacity:1}50%{opacity:.3}}
  .live-dot{width:6px;height:6px;border-radius:50%;background:#00C896;animation:pulse 2s infinite}
  .grid-2{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-3{display:grid;grid-template-columns:1fr 1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-4{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-bottom:14px}
  .grid-auto{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:12px;margin-bottom:14px}
  .card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:10px;padding:16px;margin-bottom:14px}
  .section-line{height:1px;background:var(--border-color);margin:18px 0}

  /* Mobile shell (<=768px) - the 220px fixed sidebar becomes a hidden
     off-canvas drawer toggled by a hamburger button in the topbar, so
     the handful of pages someone actually needs at 2am from a phone
     (incidents, security events, review queue) are reachable at all.
     Desktop layout above is completely untouched outside this query. */
  .hamburger-btn{display:none;background:none;border:none;color:var(--text-secondary);cursor:pointer;font-size:16px;padding:4px;align-items:center;justify-content:center}
  .sidebar-backdrop{display:none}
  @media (max-width:768px){
    .shell{grid-template-columns:1fr}
    .sidebar{position:fixed;top:0;left:0;bottom:0;width:220px;z-index:220;
      transform:translateX(-100%);transition:transform .2s ease;box-shadow:4px 0 24px rgba(0,0,0,.4)}
    .sidebar.open{transform:translateX(0)}
    .hamburger-btn{display:flex}
    .sidebar-backdrop.open{display:block;position:fixed;inset:0;background:rgba(0,0,0,.5);z-index:210}
    .topbar{padding:0 14px}
    .content-scroll{padding:14px}
  }
`;

const ALL_NAV_SECTIONS: Record<string, {icon:string; label:string; to:string; category:string}> = {
  // Infrastructure
  'infrastructure':      { icon:'◎', label:'Node Registry',    to:'/infrastructure/nodes', category:'INFRASTRUCTURE' },
  'infrastructure.service_health': { icon:'♡', label:'Service Health', to:'/infrastructure/health', category:'INFRASTRUCTURE' },
  'infrastructure.deployments': { icon:'⬆', label:'Deployments',     to:'/infrastructure/deployments', category:'INFRASTRUCTURE' },
  'infrastructure.providers': { icon:'☁', label:'Providers',        to:'/infrastructure/providers', category:'INFRASTRUCTURE' },
  'infrastructure.alerts':    { icon:'⚠', label:'Alerts',           to:'/infrastructure/alerts', category:'INFRASTRUCTURE' },
  'infrastructure.kafka':     { icon:'⇄', label:'Kafka Console',    to:'/infrastructure/kafka', category:'INFRASTRUCTURE' },
  'infrastructure.database':  { icon:'◫', label:'Database Console', to:'/infrastructure/database', category:'INFRASTRUCTURE' },

  // ML & Models
  'ml':                  { icon:'◈', label:'Model Registry',   to:'/ml/models', category:'ML & MODELS' },
  'ml.ab-testing':       { icon:'⇄', label:'A/B Testing',      to:'/ml/ab-testing', category:'ML & MODELS' },
  'ml.training':         { icon:'▶', label:'Training Jobs',    to:'/ml/training', category:'ML & MODELS' },
  'ml.evaluation':       { icon:'◎', label:'Evaluation',       to:'/ml/evaluation', category:'ML & MODELS' },

  // Platform
  'platform':            { icon:'◇', label:'Tenants',          to:'/platform/tenants', category:'PLATFORM' },
  'platform.tenants':    { icon:'◇', label:'Tenants',          to:'/platform/tenants', category:'PLATFORM' },
  'platform.users':      { icon:'◐', label:'All Users',        to:'/platform/users', category:'PLATFORM' },
  'platform.subscriptions': { icon:'◈', label:'Subscriptions', to:'/platform/subscriptions', category:'PLATFORM' },
  'platform.approvals':   { icon:'✓', label:'Approvals',       to:'/platform/approvals', category:'PLATFORM' },
  // Track 2 Wave 0.2: `workspace_templates.nav_sections` (see
  // migrations/20250101000020_senti_control_center.sql's ceo/finance/
  // superadmin seed rows, and 20250101000025's) stores the bare key
  // 'approvals', not 'platform.approvals' — the lookup at line ~154
  // (`ALL_NAV_SECTIONS[key]`) is an exact string match, so every role
  // whose resolved template included 'approvals' was silently getting
  // no Approvals nav item at all. review_queue.rs already implements
  // the endpoint; this was a pure key-naming mismatch, not a missing
  // feature. `company_memory` has the same mismatch but is deliberately
  // NOT fixed here — Company Memory doesn't exist as a feature yet
  // (Track 2 Wave 3), so there's nothing to link it to.
  'approvals':            { icon:'✓', label:'Approvals',       to:'/platform/approvals', category:'PLATFORM' },
  'platform.marketplace': { icon:'⊞', label:'Marketplace',     to:'/platform/marketplace', category:'PLATFORM' },
  'platform.flags':       { icon:'⚑', label:'Feature Flags',   to:'/platform/flags', category:'PLATFORM' },

  // Security
  'security':            { icon:'⊛', label:'Security Events',   to:'/security/events', category:'SECURITY' },
  'security.rbac':       { icon:'◯', label:'RBAC / Access',     to:'/security/rbac', category:'SECURITY' },
  'security.events':     { icon:'⊛', label:'Security Events',   to:'/security/events', category:'SECURITY' },
  'security.sessions':   { icon:'⊟', label:'Sessions',          to:'/security/sessions', category:'SECURITY' },
  'security.key-rotation': { icon:'↻', label:'Key Rotation',    to:'/security/key-rotation', category:'SECURITY' },
  'security.audit-chain': { icon:'⛓', label:'Audit Chain',      to:'/security/audit-chain', category:'SECURITY' },
  'security.watchlist':  { icon:'⊛', label:'Watchlist',        to:'/security/watchlist', category:'SECURITY' },
  'security.review-queue': { icon:'☍', label:'Review Queue',    to:'/security/review-queue', category:'SECURITY' },

  // Company Memory (Track 2 Wave 3.22, first slice built on the
  // Knowledge Graph) — real page at src/pages/CompanyMemory.tsx,
  // wired to GET /api/v2/company-memory.
  'company_memory':      { icon:'◈', label:'Company Memory',   to:'/company-memory', category:'COMPANY MEMORY' },

  // Compliance
  'compliance':          { icon:'◈', label:'Dashboard',        to:'/compliance/dashboard', category:'COMPLIANCE' },
  'compliance.dashboard': { icon:'◈', label:'Dashboard',       to:'/compliance/dashboard', category:'COMPLIANCE' },
  'compliance.consent':  { icon:'✓', label:'Consent',          to:'/compliance/consent', category:'COMPLIANCE' },
  'compliance.legal-holds': { icon:'◉', label:'Legal Holds',    to:'/compliance/legal-holds', category:'COMPLIANCE' },
  'compliance.retention': { icon:'◎', label:'Data Retention',   to:'/compliance/retention', category:'COMPLIANCE' },
  'compliance.evidence':  { icon:'◫', label:'Evidence Vault',   to:'/compliance/evidence', category:'COMPLIANCE' },
  'compliance.exports':   { icon:'⬆', label:'Regulator Export', to:'/compliance/exports', category:'COMPLIANCE' },

  // Operations
  'team':                { icon:'◐', label:'Team Members',     to:'/operations/team', category:'TEAM & OPS' },
  'operations':          { icon:'⇄', label:'Incidents',        to:'/operations/incidents', category:'TEAM & OPS' },
  'operations.access':   { icon:'⤴', label:'Access Requests',   to:'/operations/access', category:'TEAM & OPS' },
  'operations.jobs':     { icon:'⏱', label:'Scheduled Jobs',   to:'/operations/jobs', category:'TEAM & OPS' },
  'operations.incidents': { icon:'⚡', label:'Incidents',       to:'/operations/incidents', category:'TEAM & OPS' },
  'operations.workflows': { icon:'⇄', label:'Workflows',        to:'/operations/workflows', category:'TEAM & OPS' },
  'operations.notifications': { icon:'◈', label:'Notifications', to:'/operations/notifications', category:'TEAM & OPS' },
  'operations.announcements': { icon:'◈', label:'Announcements', to:'/operations/announcements', category:'TEAM & OPS' },
  'operations.changelog': { icon:'⊟', label:'Changelog',        to:'/operations/changelog', category:'TEAM & OPS' },

  // Command centre (migration 133 gives these keys to the staff templates)
  'command.connectors': { icon:'⇄', label:'Connectors', to:'/command/connectors', category:'COMMAND CENTRE' },
  'command.releases': { icon:'⬆', label:'Releases & tests', to:'/command/releases', category:'COMMAND CENTRE' },
  'command.roadmap': { icon:'◫', label:'Roadmap', to:'/command/roadmap', category:'COMMAND CENTRE' },
  'command.support': { icon:'◐', label:'Support', to:'/command/support', category:'COMMAND CENTRE' },
  'command.data-quality': { icon:'◎', label:'Data quality', to:'/command/data-quality', category:'COMMAND CENTRE' },
  'command.ai-quality': { icon:'∿', label:'AI quality', to:'/command/ai-quality', category:'COMMAND CENTRE' },
  'command.financial-intelligence': { icon:'$', label:'Financial risk', to:'/command/financial-intelligence', category:'COMMAND CENTRE' },
  'command.trust': { icon:'◈', label:'Trust scores', to:'/command/trust', category:'COMMAND CENTRE' },
  'command.topology': { icon:'⊟', label:'Service map', to:'/command/topology', category:'COMMAND CENTRE' },

  // Analytics
  'analytics':           { icon:'∿', label:'Usage',            to:'/analytics/usage', category:'ANALYTICS' },
  'analytics.usage':     { icon:'∿', label:'Usage',            to:'/analytics/usage', category:'ANALYTICS' },
  'analytics.revenue':   { icon:'$', label:'Revenue',          to:'/analytics/revenue', category:'ANALYTICS' },
  'analytics.cost':      { icon:'◉', label:'Cost Dashboard',   to:'/analytics/cost', category:'ANALYTICS' },
  'analytics.tenants':   { icon:'◈', label:'Tenant Analytics', to:'/analytics/tenants', category:'ANALYTICS' },

  // Finance
  'finance':             { icon:'◈', label:'Payments',         to:'/finance/payments', category:'FINANCE' },
  'finance.payments':    { icon:'◈', label:'Payments',         to:'/finance/payments', category:'FINANCE' },
  'finance.erp':         { icon:'⇄', label:'ERP Connections',   to:'/finance/erp', category:'FINANCE' },
  'finance.docgen':      { icon:'◫', label:'Document Gen',     to:'/finance/docgen', category:'FINANCE' },
  'finance.markets':     { icon:'∿', label:'Senti Markets',    to:'/finance/markets', category:'FINANCE' },
  // Real branch rollup reporting (task #211) — GET /api/v2/admin/branches/rollup
  'finance.branches':    { icon:'⊞', label:'Branch Rollup',    to:'/finance/branches', category:'FINANCE' },

  // Settings
  'settings':            { icon:'◈', label:'System Config',    to:'/settings/config', category:'SETTINGS' },
  'settings.config':     { icon:'◈', label:'System Config',    to:'/settings/config', category:'SETTINGS' },
  'settings.kill-switches': { icon:'⊛', label:'Kill Switches',  to:'/settings/kill-switches', category:'SETTINGS' },

  // Tools — Track 2 [Backend] #1/#2: Response Composer + Senti UI
  // Runtime's first real frontend surface.
  'tools.compose':        { icon:'⊞', label:'Response Composer', to:'/tools/compose', category:'TOOLS' },
  // Open Items #2: Notification Center's real persistent/grouped view.
  'tools.notifications':  { icon:'◈', label:'Notification Center', to:'/tools/notifications', category:'TOOLS' }
};

export function WorkstationLayout() {
  useAdminWebSocket();
  const user = useAuthStore(s => s.user);
  const logout = useAuthStore(s => s.logout);
  const notifs = useNotificationStore(s => s.notifications);
  const unread = useNotificationStore(s => s.unread);
  const markRead = useNotificationStore(s => s.markRead);
  const removeNotif = useNotificationStore(s => s.remove);
  
  const [showNotifs, setShowNotifs] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [version, setVersion] = useState<string>('');
  const [theme, setTheme] = useState(() => localStorage.getItem('senti-theme') || 'dark');
  const [sidebarOpen, setSidebarOpen] = useState(false);

  const location = useLocation();

  // Close the mobile off-canvas sidebar automatically on navigation -
  // without this, tapping a nav link on a phone would leave the drawer
  // open over the freshly-loaded page.
  useEffect(() => {
    setSidebarOpen(false);
  }, [location.pathname]);

  const userRoleKey = user?.role || 'superadmin';
  const roleInfo = getRoleByKey(userRoleKey);

  // Dynamic Layout Query from backend
  const { data: workspace } = useQuery<any>({
    queryKey: ['workspace', user?.user_id],
    queryFn:  () => api.get(`/api/v2/workspace/compose`, { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  const navSections = workspace?.nav_sections || [];

  // Group Dynamic Nav Items by Category
  const categories: Record<string, { label: string; items: { key: string; label: string; icon: string; to: string }[] }> = {};
  navSections.forEach((key: string) => {
    const nav = ALL_NAV_SECTIONS[key];
    if (!nav) return;
    if (!categories[nav.category]) {
      categories[nav.category] = { label: nav.category, items: [] };
    }
    if (!categories[nav.category].items.some(i => i.to === nav.to)) {
      categories[nav.category].items.push({ key, label: nav.label, icon: nav.icon, to: nav.to });
    }
  });

  // #220: nav collapse by role. Uses the SAME roles.ts `category` +
  // ROLE_CATEGORY_NAV_GROUPS mapping the widget registry/dashboard use
  // (see senti_control_centre/src/lib/widgetRegistry.tsx) — one shared
  // role-to-relevance mapping, not a second competing taxonomy. This is
  // a UX prioritization only: `navSections` above is already the real
  // access-scoped list from GET /api/v2/workspace/compose, so nothing
  // here removes a category the staff member can't otherwise reach —
  // "More" just lets them expand to see it.
  const [moreOpen, setMoreOpen] = useState(false);
  const relevantNavGroups = roleInfo ? (ROLE_CATEGORY_NAV_GROUPS[roleInfo.category] || []) : [];
  const categoryEntries = Object.entries(categories);
  const primaryCategories = relevantNavGroups.length
    ? categoryEntries.filter(([label]) => relevantNavGroups.includes(label))
        .sort(([a], [b]) => relevantNavGroups.indexOf(a) - relevantNavGroups.indexOf(b))
    : categoryEntries;
  const overflowCategories = relevantNavGroups.length
    ? categoryEntries.filter(([label]) => !relevantNavGroups.includes(label))
    : [];

  // Cmd+K Event Handler
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        setPaletteOpen(true);
      }
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, []);

  // Check if current route path is allowed based on Compose API
  const isPathAllowed = () => {
    if (userRoleKey === 'superadmin') return true;
    const currentPath = location.pathname;
    if (currentPath === '/' || currentPath === '/login' || currentPath.startsWith('/set-password/') || currentPath === '/account/security') return true;

    return navSections.some((key: string) => {
      const nav = ALL_NAV_SECTIONS[key];
      if (!nav) return false;
      return currentPath === nav.to || currentPath.startsWith(nav.to + '/');
    });
  };

  useEffect(() => {
    if (theme === 'light') {
      document.documentElement.classList.add('light-mode');
    } else {
      document.documentElement.classList.remove('light-mode');
    }
    localStorage.setItem('senti-theme', theme);
  }, [theme]);

  const toggleTheme = () => {
    setTheme(t => (t === 'dark' ? 'light' : 'dark'));
  };

  useEffect(() => {
    adminApi
      .changelog({ limit: 1 })
      .then(d => {
        if (d?.entries?.[0]?.version) setVersion(d.entries[0].version);
      })
      .catch(() => {});
  }, []);

  const handleLogout = async () => {
    await adminApi.config().catch(() => {});
    logout();
  };

  return (
    <>
      <style>{STYLE}</style>
      <div className="shell">
        {/* Mobile-only backdrop - tapping it closes the off-canvas sidebar */}
        <div className={`sidebar-backdrop${sidebarOpen ? ' open' : ''}`} onClick={() => setSidebarOpen(false)} />

        {/* Sidebar */}
        <div className={`sidebar${sidebarOpen ? ' open' : ''}`}>
          <div className="sb-brand">
            <div className="sb-logo">Senti</div>
            <div className="sb-tag">Control Center</div>
            <div className="sb-role-tag">{roleInfo?.name || userRoleKey}</div>
          </div>
          <nav className="sb-nav">
            <div className="nav-section-label">PERSONAL</div>
            <NavLink to="/" end className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}>
              <span className="nav-icon">◉</span> My Day
            </NavLink>
            {/* #222: personal account security (sessions/passkeys) —
                always visible like My Day, not gated by the dynamic
                nav_sections list since it's per-staff-member, not
                role-scoped. */}
            <NavLink to="/account/security" className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}>
              <span className="nav-icon">⚿</span> Security
            </NavLink>

            {primaryCategories.map(([label, sec]) => (
              <div key={label}>
                <div className="nav-section-label">{sec.label}</div>
                {sec.items.map(item => (
                  <NavLink
                    key={item.key}
                    to={item.to}
                    className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}
                  >
                    <span className="nav-icon">{item.icon}</span>
                    {item.label}
                  </NavLink>
                ))}
              </div>
            ))}

            {/* #220: role-irrelevant nav categories collapse behind "More"
                rather than disappearing — role categories are a UX
                prioritization, not a hard permission boundary. */}
            {overflowCategories.length > 0 && (
              <div>
                <div
                  className="nav-section-label"
                  style={{ cursor: 'pointer', display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}
                  onClick={() => setMoreOpen(o => !o)}
                >
                  <span>More</span>
                  <span style={{ fontSize: 9 }}>{moreOpen ? '▾' : '▸'}</span>
                </div>
                {moreOpen && overflowCategories.map(([label, sec]) => (
                  <div key={label}>
                    <div className="nav-section-label">{sec.label}</div>
                    {sec.items.map(item => (
                      <NavLink
                        key={item.key}
                        to={item.to}
                        className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}
                      >
                        <span className="nav-icon">{item.icon}</span>
                        {item.label}
                      </NavLink>
                    ))}
                  </div>
                ))}
              </div>
            )}
          </nav>
          <div className="sb-footer">
            <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
              <div
                style={{
                  width: 26,
                  height: 26,
                  borderRadius: '50%',
                  background: 'var(--accent-blue)',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  fontSize: 9,
                  fontWeight: 700,
                  color: 'var(--ink-on-accent)',
                  flexShrink: 0
                }}
              >
                {user?.display_name?.charAt(0) || 'S'}
              </div>
              <div style={{ flex: 1, overflow: 'hidden' }}>
                <div
                  style={{
                    fontSize: 11,
                    fontWeight: 600,
                    color: 'var(--text-secondary)',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                    whiteSpace: 'nowrap'
                  }}
                >
                  {workspace?.display_name || user?.display_name || 'User'}
                </div>
                <div style={{ fontSize: 9, color: 'var(--text-muted)', fontFamily: 'monospace' }}>
                  {user?.employee_id || 'SENTI-00000'}
                </div>
              </div>
              <button
                onClick={handleLogout}
                style={{ background: 'none', border: 'none', color: 'var(--text-muted)', cursor: 'pointer', fontSize: 12 }}
              >
                ⏻
              </button>
            </div>
          </div>
        </div>

        {/* Main */}
        <div className="main-area">
          {/* Topbar */}
          <div className="topbar">
            <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
              <button
                className="hamburger-btn"
                aria-label={sidebarOpen ? 'Close menu' : 'Open menu'}
                onClick={() => setSidebarOpen(o => !o)}
              >
                {sidebarOpen ? '✕' : '☰'}
              </button>
              <div className="live-dot" />
              <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Live</span>
              <span style={{ fontSize: 10, color: 'var(--text-muted)', marginLeft: 8 }}>|</span>
              <button className="ds-focus-ring" onClick={() => setPaletteOpen(true)}
                style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:8,color:'var(--text-muted)',
                  fontSize:11,padding:'4px 14px',cursor:'pointer',display:'flex',alignItems:'center',gap:8}}>
                Search or jump to... <span style={{opacity:.5}}>⌘K</span>
              </button>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
              {version && (
                <span
                  style={{
                    fontSize: 9,
                    fontWeight: 700,
                    padding: '2px 8px',
                    borderRadius: 10,
                    background: 'rgba(245,160,0,.15)',
                    color: 'var(--accent-amber-text)',
                    border: '1px solid rgba(245,160,0,.25)'
                  }}
                >
                  {version}
                </span>
              )}
              {/* Theme Toggle */}
              <button
                onClick={toggleTheme}
                style={{
                  background: 'none',
                  border: 'none',
                  color: 'var(--text-secondary)',
                  cursor: 'pointer',
                  fontSize: '14px',
                  padding: '4px',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  transition: 'transform 0.15s ease'
                }}
                title={theme === 'dark' ? 'Switch to Light Mode' : 'Switch to Dark Mode'}
              >
                {theme === 'dark' ? '☀' : '☾'}
              </button>

              {/* Inbox Bell */}
              <WorkInboxBell userId={user?.user_id} />
              
              {/* Notification bell */}
              <div style={{ position: 'relative' }}>
                <button
                  className="notif-bell"
                  onClick={() => {
                    setShowNotifs(!showNotifs);
                    markRead();
                  }}
                >
                  🔔
                  {unread > 0 && <span className="notif-badge">{unread > 9 ? '9+' : unread}</span>}
                </button>
                {showNotifs && (
                  <div
                    style={{
                      position: 'absolute',
                      right: 0,
                      top: 'calc(100% + 8px)',
                      width: 320,
                      background: 'var(--bg-card)',
                      border: '1px solid var(--border-color)',
                      borderRadius: 10,
                      zIndex: 100,
                      overflow: 'hidden'
                    }}
                  >
                    <div
                      style={{
                        padding: '10px 14px',
                        borderBottom: '1px solid var(--border-color)',
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center'
                      }}
                    >
                      <span style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)' }}>
                        System Notices
                      </span>
                      <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
                        <NavLink to="/tools/notifications" onClick={() => setShowNotifs(false)}
                          style={{ fontSize: 9, color: 'var(--accent-blue-text)', textDecoration: 'none' }}>
                          View all
                        </NavLink>
                        <button
                          onClick={() => useNotificationStore.getState().clearAll()}
                          style={{ fontSize: 9, color: 'var(--text-muted)', background: 'none', border: 'none', cursor: 'pointer' }}
                        >
                          Clear all
                        </button>
                      </div>
                    </div>
                    <div style={{ maxHeight: 300, overflowY: 'auto' }}>
                      {notifs.length === 0 ? (
                        <div style={{ padding: '20px', textAlign: 'center', color: 'var(--text-muted)', fontSize: 11 }}>
                          No notifications
                        </div>
                      ) : (
                        notifs.map(n => (
                          <div
                            key={n.id}
                            style={{
                              padding: '10px 14px',
                              borderBottom: '1px solid rgba(10,24,40,.6)',
                              display: 'flex',
                              gap: 10,
                              alignItems: 'flex-start'
                            }}
                          >
                            <span style={{
                              width: 8, height: 8, borderRadius: '50%', flexShrink: 0, marginTop: 4,
                              background: n.type === 'error' ? '#FF3858' : n.type === 'warning' ? '#F5A000' : n.type === 'success' ? '#00C896' : 'var(--accent-blue)',
                            }} />

                            <div style={{ flex: 1 }}>
                              <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>
                                {n.title}
                              </div>
                              <div style={{ fontSize: 10, color: 'var(--text-muted)', marginTop: 2 }}>
                                {n.message}
                              </div>
                            </div>
                            <button
                              onClick={() => removeNotif(n.id)}
                              style={{
                                background: 'none',
                                border: 'none',
                                color: 'var(--text-muted)',
                                cursor: 'pointer',
                                fontSize: 12
                              }}
                            >
                              ✕
                            </button>
                          </div>
                        ))
                      )}
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>

          <AttentionStrip />

          {/* Page content */}
          <div className="content-scroll">
            {isPathAllowed() ? (
              <RouteErrorBoundary key={location.pathname}>
                <Outlet />
              </RouteErrorBoundary>
            ) : (
              <AccessDeniedPage requiredSection={location.pathname} />
            )}
          </div>
        </div>
      </div>
      
      <CommandPalette open={paletteOpen} onClose={() => setPaletteOpen(false)} />
      <ToastStack />
    </>
  );
}
export default WorkstationLayout;
