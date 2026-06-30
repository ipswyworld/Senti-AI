const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const getCookie = (name) => {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;
};

const sentiFetch = async (path, options = {}) => {
  const token = getCookie('senti_business_token') || localStorage.getItem('senti_token') || '';
  const resp = await fetch(`${API_URL}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
      ...(options.headers || {}),
    },
  });

  if (resp.status === 401) {
    document.cookie = 'senti_business_token=; Max-Age=0; path=/;';
    window.location.href = '/login';
    return null;
  }

  if (!resp.ok) {
    const err = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new Error(err.error || 'Request failed');
  }

  return resp.status === 204 ? null : resp.json();
};

export { sentiFetch, API_URL };
