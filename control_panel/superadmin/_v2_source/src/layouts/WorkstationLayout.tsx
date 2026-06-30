import { useState, useEffect } from 'react';
import { Outlet, NavLink, useNavigate, useLocation } from 'react-router-dom';
import { useAdminWebSocket } from '../hooks/useWebSocket';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';
import { adminApi } from '../lib/api';
import { getWorkstationConfig } from '../lib/workstations';
import { getRoleByKey } from '../lib/roles';
import { AccessDeniedPage } from '../components/PermissionGuard';

const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@600;700;800&family=Inter:wght@300;400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');
  *{margin:0;padding:0;box-sizing:border-box}
  body{font-family:"Inter",sans-serif;background:var(--bg-primary);color:var(--text-secondary);min-height:100vh}
  .shell{display:grid;grid-template-columns:220px 1fr;height:100vh;overflow:hidden}
  .sidebar{background:var(--bg-secondary);border-right:1px solid var(--border-color);display:flex;flex-direction:column;overflow:hidden}
  .main-area{display:flex;flex-direction:column;overflow:hidden}
  .topbar{background:var(--bg-secondary);border-bottom:1px solid var(--border-color);padding:0 24px;height:48px;display:flex;align-items:center;justify-content:space-between;flex-shrink:0}
  .content-scroll{flex:1;overflow-y:auto;padding:24px 28px;background:var(--bg-primary)}
  .sb-brand{padding:14px 14px 10px;border-bottom:1px solid var(--border-color);flex-shrink:0}
  .sb-logo{font-family:"Syne",sans-serif;font-size:16px;font-weight:800;color:var(--text-primary)}
  .sb-tag{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:#F5A000;margin-top:1px}
  .sb-role-tag{font-size:8px;font-weight:600;background:rgba(59,127,255,0.15);color:#3B7FFF;border:1px solid rgba(59,127,255,0.25);padding:1px 4px;border-radius:3px;display:inline-block;margin-top:4px;text-transform:uppercase}
  .sb-nav{flex:1;overflow-y:auto;padding:6px 5px}
  .sb-nav::-webkit-scrollbar{width:3px}
  .sb-nav::-webkit-scrollbar-thumb{background:var(--border-color);border-radius:2px}
  .nav-section-label{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:var(--text-muted);padding:8px 8px 3px;user-select:none}
  .nav-item{display:flex;align-items:center;gap:7px;padding:5px 8px;border-radius:6px;cursor:pointer;font-size:11px;font-weight:500;color:var(--text-secondary);margin-bottom:1px;transition:all .12s;text-decoration:none;white-space:nowrap}
  .nav-item:hover{background:var(--bg-hover);color:var(--text-primary)}
  .nav-item.active{background:var(--bg-active);color:#3B7FFF;font-weight:700}
  .nav-icon{width:14px;display:flex;align-items:center;justify-content:center;font-size:11px;flex-shrink:0}
  .sb-footer{padding:10px 14px;border-top:1px solid var(--border-color);flex-shrink:0}
  .notif-bell{position:relative;cursor:pointer;background:none;border:none;color:var(--text-secondary);font-size:16px;padding:4px}
  .notif-badge{position:absolute;top:0;right:0;width:14px;height:14px;border-radius:50%;background:#FF3858;color:white;font-size:8px;font-weight:700;display:flex;align-items:center;justify-content:center}
  @keyframes pulse{0%,100%{opacity:1}50%{opacity:.3}}
  .live-dot{width:6px;height:6px;border-radius:50%;background:#00C896;animation:pulse 2s infinite}
  .grid-2{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-3{display:grid;grid-template-columns:1fr 1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-4{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-bottom:14px}
  .grid-auto{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:12px;margin-bottom:14px}
  .card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:10px;padding:16px;margin-bottom:14px}
  .section-line{height:1px;background:var(--border-color);margin:18px 0}
`;

interface WorkstationLayoutProps {
  workstationKey?: string;
}

export function WorkstationLayout({ workstationKey }: WorkstationLayoutProps) {
  useAdminWebSocket();
  const user = useAuthStore(s => s.user);
  const logout = useAuthStore(s => s.logout);
  const navigate = useNavigate();
  const notifs = useNotificationStore(s => s.notifications);
  const unread = useNotificationStore(s => s.unread);
  const markRead = useNotificationStore(s => s.markRead);
  const removeNotif = useNotificationStore(s => s.remove);
  const [showNotifs, setShowNotifs] = useState(false);
  const [version, setVersion] = useState<string>('');
  const [theme, setTheme] = useState(() => localStorage.getItem('senti-theme') || 'dark');

  const location = useLocation();

  // Resolve which workstation to render
  const userRoleKey = user?.role || 'superadmin';
  const roleInfo = getRoleByKey(userRoleKey);
  const resolvedWorkstationKey = 'superadmin';
  const config = getWorkstationConfig(resolvedWorkstationKey);

  // Check if current route path is allowed in the workstation config
  const isPathAllowed = () => {
    if (userRoleKey === 'superadmin') return true;
    const currentPath = location.pathname;
    if (currentPath === '/' || currentPath === '/login' || currentPath.startsWith('/set-password/')) return true;

    // Check if the current route is listed in the workstation sections
    return config.sections.some(section =>
      section.items.some(item => {
        if (item.path === '/') return currentPath === '/';
        return currentPath === item.path || currentPath.startsWith(item.path + '/');
      })
    );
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
        {/* Sidebar */}
        <div className="sidebar">
          <div className="sb-brand">
            <div className="sb-logo">Senti AI</div>
            <div className="sb-tag">{config.name}</div>
            <div className="sb-role-tag">{roleInfo?.name || userRoleKey}</div>
          </div>
          <nav className="sb-nav">
            {config.sections.map(section => (
              <div key={section.label}>
                <div className="nav-section-label">{section.label}</div>
                {section.items.map(item => (
                  <NavLink
                    key={item.path}
                    to={item.path}
                    end={item.path === '/'}
                    className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}
                  >
                    <span className="nav-icon">{item.icon}</span>
                    {item.label}
                  </NavLink>
                ))}
              </div>
            ))}
          </nav>
          <div className="sb-footer">
            <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
              <div
                style={{
                  width: 26,
                  height: 26,
                  borderRadius: '50%',
                  background: 'linear-gradient(135deg,#3B7FFF,#00C896)',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  fontSize: 9,
                  fontWeight: 700,
                  color: 'white',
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
                  {user?.display_name || 'User'}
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
              <div className="live-dot" />
              <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Live</span>
              <span style={{ fontSize: 10, color: 'var(--text-muted)', marginLeft: 8 }}>|</span>
              <span style={{ fontSize: 10, color: 'var(--text-muted)', fontWeight: 500 }}>
                {config.subtitle}
              </span>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
              {version && (
                <span
                  style={{
                    fontSize: 9,
                    fontWeight: 700,
                    padding: '2px 8px',
                    borderRadius: 20,
                    background: 'rgba(245,160,0,.15)',
                    color: '#F5A000',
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
                {theme === 'dark' ? '☀️' : '🌙'}
              </button>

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
                      boxShadow: '0 10px 40px rgba(0,0,0,.5)',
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
                        Notifications
                      </span>
                      <button
                        onClick={() => useNotificationStore.getState().clearAll()}
                        style={{ fontSize: 9, color: 'var(--text-muted)', background: 'none', border: 'none', cursor: 'pointer' }}
                      >
                        Clear all
                      </button>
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
                            <span style={{ fontSize: 14, flexShrink: 0 }}>
                              {n.type === 'error' ? '🔴' : n.type === 'warning' ? '🟡' : n.type === 'success' ? '🟢' : '🔵'}
                            </span>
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

          {/* Page content */}
          <div className="content-scroll">
            {isPathAllowed() ? (
              <Outlet />
            ) : (
              <AccessDeniedPage requiredWorkstation={resolvedWorkstationKey} currentRole={userRoleKey} />
            )}
          </div>
        </div>
      </div>
    </>
  );
}
export default WorkstationLayout;
