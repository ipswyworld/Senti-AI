// frontend/apps/superadmin/src/layouts/DashboardLayout.tsx

import { useState, useEffect } from 'react';
import { Outlet, NavLink, useNavigate } from 'react-router-dom';
import { useAdminWebSocket } from '../hooks/useWebSocket';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';
import { adminApi } from '../lib/api';

const NAV = [
  { section: 'OVERVIEW', items: [
    { to: '/',                  icon: '◉', label: 'Dashboard'          },
  ]},
  { section: 'INFRASTRUCTURE', items: [
    { to: '/infrastructure/nodes',     icon: '◎', label: 'Node Registry'    },
    { to: '/infrastructure/health',    icon: '♡', label: 'Service Health'   },
    { to: '/infrastructure/deployments',icon:'⬆', label: 'Deployments'      },
    { to: '/infrastructure/providers', icon: '☁', label: 'Providers'        },
    { to: '/infrastructure/alerts',    icon: '⚠', label: 'Alerts'           },
    { to: '/infrastructure/kafka',     icon: '⇄', label: 'Kafka'            },
    { to: '/infrastructure/database',  icon: '◫', label: 'Database'         },
  ]},
  { section: 'ML & MODELS', items: [
    { to: '/ml/models',     icon: '◈', label: 'Model Registry'  },
    { to: '/ml/ab-testing', icon: '⇄', label: 'A/B Testing'     },
    { to: '/ml/training',   icon: '▶', label: 'Training Jobs'   },
    { to: '/ml/evaluation', icon: '◎', label: 'Evaluation'      },
  ]},
  { section: 'PLATFORM', items: [
    { to: '/platform/tenants',       icon: '◇', label: 'Tenants'        },
    { to: '/platform/users',         icon: '◐', label: 'All Users'      },
    { to: '/platform/subscriptions', icon: '◈', label: 'Subscriptions'  },
    { to: '/platform/approvals',     icon: '✓', label: 'Approvals'      },
    { to: '/platform/marketplace',   icon: '⊞', label: 'Marketplace'   },
    { to: '/platform/flags',         icon: '⚑', label: 'Feature Flags' },
  ]},
  { section: 'SECURITY', items: [
    { to: '/security/rbac',          icon: '◯', label: 'RBAC / Access'  },
    { to: '/security/events',        icon: '⊛', label: 'Security Events'},
    { to: '/security/sessions',      icon: '⊟', label: 'Sessions'       },
    { to: '/security/key-rotation',  icon: '↻', label: 'Key Rotation'   },
    { to: '/security/audit-chain',   icon: '⛓', label: 'Audit Chain'   },
    { to: '/security/watchlist',     icon: '⊛', label: 'Watchlist'      },
    { to: '/security/review-queue',  icon: '☍', label: 'Review Queue'   },
  ]},
  { section: 'COMPLIANCE', items: [
    { to: '/compliance/dashboard',   icon: '◈', label: 'Dashboard'       },
    { to: '/compliance/consent',     icon: '✓', label: 'Consent'         },
    { to: '/compliance/legal-holds', icon: '◉', label: 'Legal Holds'     },
    { to: '/compliance/retention',   icon: '◎', label: 'Data Retention'  },
    { to: '/compliance/evidence',    icon: '◫', label: 'Evidence Vault'  },
    { to: '/compliance/exports',     icon: '⬆', label: 'Regulator Export'},
  ]},
  { section: 'TEAM & OPS', items: [
    { to: '/operations/team',         icon: '◐', label: 'Team Members'   },
    { to: '/operations/access',       icon: '⤴', label: 'Access Requests'},
    { to: '/operations/jobs',         icon: '⏱', label: 'Scheduled Jobs' },
    { to: '/operations/incidents',    icon: '⚡', label: 'Incidents'      },
    { to: '/operations/workflows',    icon: '⇄', label: 'Workflows'       },
    { to: '/operations/notifications',icon: '◈', label: 'Notifications'  },
    { to: '/operations/announcements',icon: '◈', label: 'Announcements'  },
    { to: '/operations/changelog',    icon: '⊟', label: 'Changelog'       },
  ]},
  { section: 'ANALYTICS', items: [
    { to: '/analytics/usage',     icon: '∿', label: 'Usage'           },
    { to: '/analytics/revenue',   icon: '$', label: 'Revenue'         },
    { to: '/analytics/cost',      icon: '◉', label: 'Cost Dashboard' },
    { to: '/analytics/tenants',   icon: '◈', label: 'Tenant Analytics'},
  ]},
  { section: 'FINANCE', items: [
    { to: '/finance/payments',  icon: '◈', label: 'Payments'          },
    { to: '/finance/erp',       icon: '⇄', label: 'ERP Connections'  },
    { to: '/finance/docgen',    icon: '◫', label: 'Document Gen'      },
    { to: '/finance/markets',   icon: '∿', label: 'Senti Markets'     },
  ]},
  { section: 'SETTINGS', items: [
    { to: '/settings/config',        icon: '◈', label: 'System Config' },
    { to: '/settings/kill-switches', icon: '⊛', label: 'Kill Switches' },
  ]},
];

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

export function DashboardLayout() {
  useAdminWebSocket();
  const user         = useAuthStore(s => s.user);
  const logout       = useAuthStore(s => s.logout);
  const navigate     = useNavigate();
  const notifs       = useNotificationStore(s => s.notifications);
  const unread       = useNotificationStore(s => s.unread);
  const markRead     = useNotificationStore(s => s.markRead);
  const removeNotif  = useNotificationStore(s => s.remove);
  const [showNotifs, setShowNotifs] = useState(false);
  const [version,    setVersion]    = useState<string>('');
  const [theme,      setTheme]      = useState(() => localStorage.getItem('senti-theme') || 'dark');

  useEffect(() => {
    if (theme === 'light') {
      document.documentElement.classList.add('light-mode');
    } else {
      document.documentElement.classList.remove('light-mode');
    }
    localStorage.setItem('senti-theme', theme);
  }, [theme]);

  const toggleTheme = () => {
    setTheme(t => t === 'dark' ? 'light' : 'dark');
  };

  useEffect(() => {
    adminApi.changelog({ limit: 1 }).then(d => {
      if (d?.entries?.[0]?.version) setVersion(d.entries[0].version);
    }).catch(() => {});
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
            <div className="sb-tag">Superadmin Control Room</div>
          </div>
          <nav className="sb-nav">
            {NAV.map(section => (
              <div key={section.section}>
                <div className="nav-section-label">{section.section}</div>
                {section.items.map(item => (
                  <NavLink key={item.to} to={item.to} end={item.to === '/'}
                    className={({ isActive }) => `nav-item${isActive ? ' active' : ''}`}>
                    <span className="nav-icon">{item.icon}</span>
                    {item.label}
                  </NavLink>
                ))}
              </div>
            ))}
          </nav>
          <div className="sb-footer">
            <div style={{display:'flex',alignItems:'center',gap:8}}>
              <div style={{width:26,height:26,borderRadius:'50%',
                background:'linear-gradient(135deg,#3B7FFF,#00C896)',
                display:'flex',alignItems:'center',justifyContent:'center',
                fontSize:9,fontWeight:700,color:'white',flexShrink:0}}>
                {user?.display_name?.charAt(0) || 'S'}
              </div>
              <div style={{flex:1,overflow:'hidden'}}>
                <div style={{fontSize:11,fontWeight:600,color:'var(--text-secondary)',
                  overflow:'hidden',textOverflow:'ellipsis',whiteSpace:'nowrap'}}>
                  {user?.display_name || 'Superadmin'}
                </div>
                <div style={{fontSize:9,color:'var(--text-muted)',fontFamily:'monospace'}}>
                  {user?.employee_id || 'SENTI-00000'}
                </div>
              </div>
              <button onClick={handleLogout}
                style={{background:'none',border:'none',color:'var(--text-muted)',cursor:'pointer',fontSize:12}}>
                ⏻
              </button>
            </div>
          </div>
        </div>

        {/* Main */}
        <div className="main-area">
          {/* Topbar */}
          <div className="topbar">
            <div style={{display:'flex',alignItems:'center',gap:12}}>
              <div className="live-dot" />
              <span style={{fontSize:10,color:'var(--text-muted)'}}>Live</span>
            </div>
            <div style={{display:'flex',alignItems:'center',gap:10}}>
              {version && (
                <span style={{fontSize:9,fontWeight:700,padding:'2px 8px',borderRadius:20,
                  background:'rgba(245,160,0,.15)',color:'#F5A000',border:'1px solid rgba(245,160,0,.25)'}}>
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
              <div style={{position:'relative'}}>
                <button className="notif-bell" onClick={() => { setShowNotifs(!showNotifs); markRead(); }}>
                  🔔
                  {unread > 0 && <span className="notif-badge">{unread > 9 ? '9+' : unread}</span>}
                </button>
                {showNotifs && (
                  <div style={{position:'absolute',right:0,top:'calc(100% + 8px)',width:320,
                    background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:10,
                    boxShadow:'0 10px 40px rgba(0,0,0,.5)',zIndex:100,overflow:'hidden'}}>
                    <div style={{padding:'10px 14px',borderBottom:'1px solid var(--border-color)',
                      display:'flex',justifyContent:'space-between',alignItems:'center'}}>
                      <span style={{fontSize:12,fontWeight:700,color:'var(--text-primary)'}}>Notifications</span>
                      <button onClick={() => useNotificationStore.getState().clearAll()}
                        style={{fontSize:9,color:'var(--text-muted)',background:'none',border:'none',cursor:'pointer'}}>
                        Clear all
                      </button>
                    </div>
                    <div style={{maxHeight:300,overflowY:'auto'}}>
                      {notifs.length === 0 ? (
                        <div style={{padding:'20px',textAlign:'center',color:'var(--text-muted)',fontSize:11}}>
                          No notifications
                        </div>
                      ) : notifs.map(n => (
                        <div key={n.id}
                          style={{padding:'10px 14px',borderBottom:'1px solid rgba(10,24,40,.6)',
                            display:'flex',gap:10,alignItems:'flex-start'}}>
                          <span style={{fontSize:14,flexShrink:0}}>
                            {n.type==='error'?'🔴':n.type==='warning'?'🟡':n.type==='success'?'🟢':'🔵'}
                          </span>
                          <div style={{flex:1}}>
                            <div style={{fontSize:11,fontWeight:600,color:'var(--text-primary)'}}>{n.title}</div>
                            <div style={{fontSize:10,color:'var(--text-muted)',marginTop:2}}>{n.message}</div>
                          </div>
                          <button onClick={() => removeNotif(n.id)}
                            style={{background:'none',border:'none',color:'var(--text-muted)',cursor:'pointer',fontSize:12}}>
                            ✕
                          </button>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>

          {/* Page content */}
          <div className="content-scroll">
            <Outlet />
          </div>
        </div>
      </div>
    </>
  );
}
