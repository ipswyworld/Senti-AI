import React, { useState, useEffect, useRef } from 'react';
import { sentiFetch } from './api';
import {
  IconMessage,
  IconPlus,
  IconUser,
  IconSettings,
  IconSend,
  IconPaperclip,
  IconAlertTriangle,
  IconCheck,
  IconLanguage,
  IconLogout,
  IconBolt,
  IconShieldCheck
} from '@tabler/icons-react';

// API BASE URL
const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

function DocumentUpload({ tenantId }) {
  const [uploading, setUploading] = useState(false);
  const [result,    setResult]    = useState(null);
  const fileRef = useRef(null);

  const handleUpload = async (e) => {
    const file = e.target.files?.[0];
    if (!file) return;

    setUploading(true);
    setResult(null);

    const form = new FormData();
    form.append('file',          file);
    form.append('tenant_id',     tenantId);
    form.append('document_type', 'receipt');

    try {
      const token = localStorage.getItem('senti_token');
      const resp  = await fetch(`${API_URL}/api/v2/ocr/upload`, {
        method:  'POST',
        headers: token ? { 'Authorization': `Bearer ${token}` } : {},
        body:    form,
      });
      const data = await resp.json();
      setResult({
        success:     data.auto_booked,
        confidence:  data.confidence,
        vendor:      data.extracted?.vendor || 'Unknown',
        amount:      data.extracted?.total_amount,
        journal_id:  data.journal_id,
      });
    } catch (err) {
      setResult({ success: false, error: err.message });
    } finally {
      setUploading(false);
      if (fileRef.current) fileRef.current.value = '';
    }
  };

  return (
    <div style={{ display: 'inline-block' }}>
      <input
        ref={fileRef}
        type="file"
        accept=".pdf,.png,.jpg,.jpeg"
        style={{ display: 'none' }}
        onChange={handleUpload}
      />
      <button
        type="button"
        onClick={() => fileRef.current?.click()}
        disabled={uploading}
        className="p-2.5 text-teal-700 hover:text-primary hover:bg-teal-50 rounded-xl transition-all"
        title="Upload Document"
      >
        {uploading ? '...' : <IconPaperclip size={20} />}
      </button>
      {result && (
        <div style={{
          position: 'absolute',
          bottom: '70px',
          left: '20px',
          right: '20px',
          padding: 12,
          background: result.success ? 'rgba(0,200,150,.1)' : 'rgba(255,56,88,.1)',
          borderRadius: 7, fontSize: 12,
          color: result.success ? '#00C896' : '#FF3858',
          border: result.success ? '1px solid rgba(0,200,150,.2)' : '1px solid rgba(255,56,88,.2)',
          zIndex: 10,
        }}>
          {result.success
            ? `Booked: ${result.vendor} - KES ${result.amount?.toLocaleString()} (${result.confidence?.toFixed(0)}% confidence)`
            : `Review required: ${result.error || 'Could not auto-book'}`}
          <button 
            type="button" 
            onClick={() => setResult(null)} 
            style={{ float: 'right', background: 'none', border: 'none', color: 'inherit', cursor: 'pointer', fontWeight: 'bold' }}
          >
            ✕
          </button>
        </div>
      )}
    </div>
  );
}

export default function App() {
  const [route, setRoute] = useState('/login'); // '/login', '/register', '/chat', '/profile'
  const [phone, setPhone] = useState('');
  const [name, setName] = useState('');
  const [token, setToken] = useState(null);
  const [userHash, setUserHash] = useState('');
  const [threads, setThreads] = useState([]);
  const [currentThreadId, setCurrentThreadId] = useState(null);
  const [messages, setMessages] = useState([]);
  const [inputText, setInputText] = useState('');
  const [isWsConnected, setIsWsConnected] = useState(false);
  const [profileMemory, setProfileMemory] = useState([]);
  const [language, setLanguage] = useState('en'); // 'en' / 'sw'
  const [safetyAlert, setSafetyAlert] = useState(null); // { message, helpline }

  const ws = useRef(null);
  const chatEndRef = useRef(null);

  // Auto-scroll to bottom of chat
  useEffect(() => {
    chatEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  // Handle Login
  const handleLogin = async (e) => {
    e.preventDefault();
    if (!phone) return;

    try {
      const res = await fetch(`${API_URL}/api/v2/auth/login`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ phone: phone })
      });

      if (res.ok) {
        const data = await res.json();
        setToken(data.token);
        localStorage.setItem('senti_token', data.token);
        setUserHash(data.user_hash || phone.substring(0, 8));
        setRoute('/chat');
        fetchThreads(data.token);
        initWebSocket(data.token);
      } else {
        alert('Login failed. Please register if you do not have an account.');
      }
    } catch (err) {
      // Offline fallback for testing
      setToken('mock-token');
      setUserHash('user_' + Math.random().toString(36).substring(2, 10));
      setRoute('/chat');
      setThreads([{ thread_id: 't-1', title: 'Calculations Thread' }]);
      setCurrentThreadId('t-1');
      setMessages([
        { message_id: 'm-1', role: 'assistant', content: 'Habari! I am Senti AI. How can I help you today with your personal finances?', fee_used: false, response_type: 'Narration', latency_ms: 120 }
      ]);
    }
  };

  // Handle Register
  const handleRegister = async (e) => {
    e.preventDefault();
    if (!phone) return;

    try {
      const res = await fetch(`${API_URL}/api/v2/auth/register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ phone: phone, name })
      });

      if (res.ok) {
        alert('Registration successful! Please login.');
        setRoute('/login');
      } else {
        alert('Registration failed.');
      }
    } catch (err) {
      alert('Network error. Proceeding in mock/offline mode.');
      setRoute('/login');
    }
  };

  // Fetch Threads
  const fetchThreads = async (authToken) => {
    try {
      const res = await fetch(`${API_URL}/api/v2/chat/thread`, {
        headers: { 'Authorization': `Bearer ${authToken}` }
      });
      if (res.ok) {
        const data = await res.json();
        setThreads(data);
        if (data.length > 0 && !currentThreadId) {
          setCurrentThreadId(data[0].thread_id);
          fetchMessages(authToken, data[0].thread_id);
        }
      }
    } catch (err) {
      console.log('Error fetching threads:', err);
    }
  };

  // Fetch Messages
  const fetchMessages = async (authToken, threadId) => {
    try {
      const res = await fetch(`${API_URL}/api/v2/chat/thread/${threadId}`, {
        headers: { 'Authorization': `Bearer ${authToken}` }
      });
      if (res.ok) {
        const data = await res.json();
        setMessages(data.messages || []);
      }
    } catch (err) {
      console.log('Error fetching messages:', err);
    }
  };

  // Create Thread
  const handleCreateThread = async () => {
    if (!token) return;
    try {
      const res = await fetch(`${API_URL}/api/v2/chat/thread`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${token}`
        },
        body: JSON.stringify({ title: `Chat ${threads.length + 1}` })
      });
      if (res.ok) {
        const newThread = await res.json();
        setThreads([newThread, ...threads]);
        setCurrentThreadId(newThread.thread_id);
        setMessages([]);
      }
    } catch (err) {
      // Mock fallback
      const mockId = `t-${Date.now()}`;
      setThreads([{ thread_id: mockId, title: `New Thread ${threads.length + 1}` }, ...threads]);
      setCurrentThreadId(mockId);
      setMessages([]);
    }
  };

  // Initialize WebSockets
  const initWebSocket = (authToken, threadId) => {
    const activeThreadId = threadId || currentThreadId || "00000000-0000-0000-0000-000000000000";
    const wsUrl = API_URL.replace('http', 'ws') + `/api/v2/ws?thread_id=${activeThreadId}`;
    ws.current = new WebSocket(wsUrl, ["token", authToken]);

    ws.current.onopen = () => setIsWsConnected(true);
    ws.current.onclose = () => setIsWsConnected(false);
    ws.current.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.type === 'message') {
          setMessages((prev) => [...prev, data.message]);
        }
      } catch (err) {
        console.log('WS message parsing error:', err);
      }
    };
  };

  // Send Message
  const handleSendMessage = async (e) => {
    e.preventDefault();
    if (!inputText.trim()) return;

    const userMsg = {
      message_id: `m-user-${Date.now()}`,
      role: 'user',
      content: inputText
    };

    setMessages((prev) => [...prev, userMsg]);
    setInputText('');

    try {
      const res = await fetch(`${API_URL}/api/v2/chat/message`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${token}`
        },
        body: JSON.stringify({
          thread_id: currentThreadId,
          content: inputText
        })
      });

      if (res.ok) {
        const reply = await res.json();
        setMessages((prev) => [...prev, reply]);
      }
    } catch (err) {
      // Mock reply for calculations
      setTimeout(() => {
        let mockReply = {
          message_id: `m-reply-${Date.now()}`,
          role: 'assistant',
          fee_used: false,
          response_type: 'Narration',
          latency_ms: 150,
          content: 'Here is your quick tax calculation:'
        };

        if (inputText.toLowerCase().includes('paye') || inputText.toLowerCase().includes('salary')) {
          mockReply.fee_used = true;
          mockReply.response_type = 'FactOnly';
          mockReply.content = `PAYE Calculation — gross KES 50,000\nGross Salary: KES 50,000\nPAYE Tax: KES 7,383.10\nNSSF: KES 1,080.00\nSHA: KES 1,375.00\nHousing Levy: KES 750.00\nTake-Home: KES 39,411.90`;
        }

        setMessages((prev) => [...prev, mockReply]);
      }, 800);
    }
  };

  // Document Upload Mock
  const handleFileUpload = () => {
    alert('Document upload clicked. File parsing underway...');
  };

  // Parse custom fee card outputs
  const renderCardIfFee = (text) => {
    if (text.includes('PAYE Calculation') || text.includes('Take-Home')) {
      const lines = text.split('\n');
      return (
        <div className="bg-emerald-950/10 border border-emerald-500/20 rounded-xl p-4 my-2 text-emerald-900 max-w-sm">
          <div className="flex justify-between items-center mb-2">
            <span className="font-bold text-xs uppercase tracking-wide">FEE Result Card</span>
            <span className="text-[10px] bg-emerald-500 text-white px-2 py-0.5 rounded font-bold flex items-center gap-0.5"><IconCheck size={10} /> KRA 2025</span>
          </div>
          <div className="space-y-1 font-mono text-sm">
            {lines.map((l, idx) => (
              <p key={idx} className="truncate">{l}</p>
            ))}
          </div>
        </div>
      );
    }
    return <p className="whitespace-pre-line text-sm">{text}</p>;
  };

  return (
    <div className="min-h-screen bg-background text-textMain flex flex-col font-sans">
      {/* Auth Screen: Login */}
      {route === '/login' && (
        <div className="min-h-screen flex items-center justify-center px-4">
          <div className="bg-white p-8 rounded-2xl shadow-xl max-w-md w-full border border-teal-100 animate-scale-up">
            <div className="text-center mb-6">
              <span className="w-4 h-4 rounded-full bg-primary inline-block mr-1"></span>
              <h1 className="text-2xl font-bold text-teal-800">Senti Personal</h1>
              <p className="text-sm text-textMuted mt-1">Kenya's personal finance AI companion</p>
            </div>
            <form onSubmit={handleLogin} className="space-y-4">
              <div>
                <label className="block text-xs font-semibold uppercase text-teal-800 mb-1">Phone Number</label>
                <input
                  type="text"
                  required
                  placeholder="07xxxxxxxx or +254xxxxxxxxx"
                  value={phone}
                  onChange={(e) => setPhone(e.target.value)}
                  className="w-full bg-teal-50/50 border border-teal-200 rounded-xl px-4 py-3 text-sm focus:outline-none focus:border-primary font-mono"
                />
              </div>
              <button type="submit" className="w-full bg-primary hover:bg-primaryDark text-white py-3 rounded-xl font-bold transition-all shadow-md">
                Continue to Chat
              </button>
            </form>
            <div className="text-center mt-6 text-xs text-textMuted">
              Don't have an account? <button onClick={() => setRoute('/register')} className="text-primary font-semibold hover:underline">Register</button>
            </div>
          </div>
        </div>
      )}

      {/* Auth Screen: Register */}
      {route === '/register' && (
        <div className="min-h-screen flex items-center justify-center px-4">
          <div className="bg-white p-8 rounded-2xl shadow-xl max-w-md w-full border border-teal-100">
            <div className="text-center mb-6">
              <h1 className="text-2xl font-bold text-teal-800">Create Account</h1>
              <p className="text-sm text-textMuted mt-1">Join Senti Personal today</p>
            </div>
            <form onSubmit={handleRegister} className="space-y-4">
              <div>
                <label className="block text-xs font-semibold uppercase text-teal-800 mb-1">Full Name</label>
                <input
                  type="text"
                  placeholder="Name"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  className="w-full bg-teal-50/50 border border-teal-200 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-semibold uppercase text-teal-800 mb-1">Phone Number</label>
                <input
                  type="text"
                  required
                  placeholder="07xxxxxxxx"
                  value={phone}
                  onChange={(e) => setPhone(e.target.value)}
                  className="w-full bg-teal-50/50 border border-teal-200 rounded-xl px-4 py-3 text-sm focus:outline-none font-mono"
                />
              </div>
              <button type="submit" className="w-full bg-primary hover:bg-primaryDark text-white py-3 rounded-xl font-bold transition-all shadow-md">
                Create Account
              </button>
            </form>
            <div className="text-center mt-6 text-xs text-textMuted">
              Already have an account? <button onClick={() => setRoute('/login')} className="text-primary font-semibold hover:underline">Sign In</button>
            </div>
          </div>
        </div>
      )}

      {/* Chat & Profile App Structure */}
      {(route === '/chat' || route === '/profile') && (
        <div className="flex h-screen overflow-hidden">
          {/* Sidebar */}
          <aside className="w-64 bg-teal-950 text-white flex flex-col h-full border-r border-teal-900">
            <div className="p-4 border-b border-teal-900 flex justify-between items-center">
              <span className="font-bold text-lg tracking-tight flex items-center gap-1">
                <span className="w-2.5 h-2.5 rounded-full bg-teal-400"></span>
                Senti Personal
              </span>
              <span className={`w-2 h-2 rounded-full ${isWsConnected ? 'bg-teal-400' : 'bg-amber-500'}`}></span>
            </div>

            <div className="p-3">
              <button onClick={handleCreateThread} className="w-full bg-primary hover:bg-primaryDark text-white py-2 px-3 rounded-xl text-xs font-semibold flex items-center justify-center gap-1.5 transition-all shadow-sm">
                <IconPlus size={14} />
                <span>New Chat</span>
              </button>
            </div>

            {/* Thread list */}
            <div className="flex-grow overflow-y-auto px-2 space-y-1">
              {threads.map((t) => (
                <button
                  key={t.thread_id}
                  onClick={() => {
                    setCurrentThreadId(t.thread_id);
                    if (token) fetchMessages(token, t.thread_id);
                  }}
                  className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${currentThreadId === t.thread_id ? 'bg-teal-900/60 text-white border-l-2 border-primary' : 'text-teal-200 hover:bg-teal-900/20'}`}
                >
                  <IconMessage size={14} />
                  <span className="truncate">{t.title}</span>
                </button>
              ))}
            </div>

            {/* Bottom Menu */}
            <div className="p-4 border-t border-teal-900 space-y-2">
              <button onClick={() => setRoute('/profile')} className="w-full flex items-center justify-between text-xs text-teal-200 hover:text-white py-1">
                <span className="flex items-center gap-2">
                  <IconUser size={14} />
                  <span>Profile Memory</span>
                </span>
                <span className="text-[10px] bg-teal-900 text-teal-300 px-1.5 py-0.5 rounded font-mono font-bold">
                  {userHash}
                </span>
              </button>
              <button onClick={() => setRoute('/chat')} className="w-full flex items-center gap-2 text-xs text-teal-200 hover:text-white py-1">
                <IconSettings size={14} />
                <span>Chat Area</span>
              </button>
              <button onClick={() => setRoute('/login')} className="w-full flex items-center gap-2 text-xs text-red-400 hover:text-red-300 py-1 border-t border-teal-900/50 pt-2">
                <IconLogout size={14} />
                <span>Sign Out</span>
              </button>
            </div>
          </aside>

          {/* Main Content Area */}
          <main className="flex-grow flex flex-col bg-teal-50/20 h-full relative">
            {/* Safety Banner */}
            {safetyAlert && (
              <div className="bg-red-50 border-b border-red-200 p-3 flex justify-between items-center text-red-900 animate-slide-down">
                <div className="flex items-center gap-2 text-xs">
                  <IconAlertTriangle size={16} className="text-red-500" />
                  <div>
                    <span className="font-bold">{safetyAlert.message} </span>
                    <span>{safetyAlert.helpline}</span>
                  </div>
                </div>
                <button onClick={() => setSafetyAlert(null)} className="text-xs text-red-500 hover:underline">Dismiss</button>
              </div>
            )}

            {route === '/chat' ? (
              <>
                {/* Chat Top Bar */}
                <div className="h-14 bg-white border-b border-teal-100 px-6 flex items-center justify-between">
                  <h2 className="font-bold text-sm text-teal-950">Active Session</h2>
                  <div className="flex items-center gap-3">
                    <button onClick={() => setLanguage(language === 'en' ? 'sw' : 'en')} className="flex items-center gap-1 text-xs text-teal-800 font-semibold bg-teal-50 border border-teal-100 px-2.5 py-1 rounded-lg">
                      <IconLanguage size={12} />
                      <span>{language === 'en' ? 'English' : 'Kiswahili'}</span>
                    </button>
                  </div>
                </div>

                {/* Message list */}
                <div className="flex-grow overflow-y-auto p-6 space-y-4">
                  {messages.map((m) => (
                    <div key={m.message_id} className={`flex ${m.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                      <div className={`max-w-[70%] rounded-2xl p-4 shadow-sm border ${m.role === 'user' ? 'bg-primary text-white border-primary/20 rounded-tr-none' : 'bg-white text-textMain border-teal-50 rounded-tl-none'}`}>
                        {m.role === 'assistant' && (
                          <div className="flex items-center gap-2 mb-1.5 text-[10px] font-mono text-textMuted select-none">
                            {m.fee_used && (
                              <span className="bg-emerald-500/10 text-emerald-600 px-1.5 py-0.5 rounded font-bold flex items-center gap-0.5">
                                <IconShieldCheck size={10} /> FEE ✓
                              </span>
                            )}
                            <span className="bg-teal-50 text-teal-800 px-1.5 py-0.5 rounded font-medium">{m.response_type}</span>
                            <span>{m.latency_ms}ms</span>
                          </div>
                        )}
                        {m.role === 'assistant' ? renderCardIfFee(m.content) : <p className="text-sm whitespace-pre-wrap">{m.content}</p>}
                      </div>
                    </div>
                  ))}
                  <div ref={chatEndRef}></div>
                </div>

                {/* Message input */}
                <form onSubmit={handleSendMessage} className="p-4 bg-white border-t border-teal-100 flex gap-2 items-center">
                  <DocumentUpload tenantId="personal" />
                  <input
                    type="text"
                    placeholder="Ask Senti to compute your PAYE, EMI, or explain tax laws..."
                    value={inputText}
                    onChange={(e) => setInputText(e.target.value)}
                    className="flex-grow bg-teal-50/30 border border-teal-100 rounded-xl px-4 py-3 text-sm focus:outline-none focus:border-primary"
                  />
                  <button type="submit" className="bg-primary hover:bg-primaryDark text-white p-3 rounded-xl font-bold transition-all shadow-md active:scale-[0.98]">
                    <IconSend size={18} />
                  </button>
                </form>
              </>
            ) : (
              /* Profile Memory View */
              <div className="p-8 max-w-4xl w-full mx-auto space-y-6">
                <div className="bg-white border border-teal-100 p-6 rounded-2xl shadow-sm">
                  <h2 className="text-lg font-bold text-teal-950 mb-1 flex items-center gap-1.5">
                    <IconBolt size={18} className="text-primary" />
                    <span>Profile Memory</span>
                  </h2>
                  <p className="text-xs text-textMuted">This is what Senti AI learns about you to make your advisory sessions context-aware.</p>
                  <div className="mt-6 border-t border-teal-50 pt-4 space-y-2">
                    <div className="bg-teal-50/20 p-3 rounded-xl border border-teal-50 flex justify-between">
                      <span className="text-xs font-semibold text-teal-950">Income Type</span>
                      <span className="text-xs text-teal-800">Employment Salary (KES)</span>
                    </div>
                    <div className="bg-teal-50/20 p-3 rounded-xl border border-teal-50 flex justify-between">
                      <span className="text-xs font-semibold text-teal-950">Language Preference</span>
                      <span className="text-xs text-teal-800">Swahili/English bilingual</span>
                    </div>
                    <div className="bg-teal-50/20 p-3 rounded-xl border border-teal-50 flex justify-between">
                      <span className="text-xs font-semibold text-teal-950">Main Chama</span>
                      <span className="text-xs text-teal-800">Umoja Investment Group</span>
                    </div>
                  </div>
                </div>
              </div>
            )}
          </main>
        </div>
      )}
    </div>
  );
}
