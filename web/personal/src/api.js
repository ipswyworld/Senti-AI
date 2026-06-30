const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const sentiFetch = async (path, options = {}) => {
  const token = localStorage.getItem('senti_token') || '';
  const resp = await fetch(`${API_URL}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
      ...(options.headers || {}),
    },
  });

  if (resp.status === 401) {
    localStorage.removeItem('senti_token');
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
