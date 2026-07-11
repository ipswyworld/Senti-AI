// frontend/apps/superadmin/src/App.tsx

import React from 'react';
import { BrowserRouter, Routes, Route, Navigate, useParams } from 'react-router-dom';
import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { queryClient } from './lib/queryClient';
import { useAuthStore } from './stores/authStore';
import { WorkstationLayout } from './layouts/WorkstationLayout';
import { adminApi } from './lib/api';
import SetPassword from './pages/SetPassword';

// Common Components
import { Badge } from './components/common/DataTable';
import { MetricCard } from './components/common/MetricCard';
import { DataTable } from './components/common/DataTable';

// Pages
import Login       from './pages/Login';
import Dashboard   from './pages/Dashboard';
import MyDay       from './pages/MyDay';

// Infrastructure
import NodeRegistry   from './pages/infrastructure/NodeRegistry';
import ServiceHealth  from './pages/infrastructure/ServiceHealth';
import KafkaConsole   from './pages/infrastructure/KafkaConsole';
import DatabaseConsole from './pages/infrastructure/DatabaseConsole';

// ML
import ModelRegistry  from './pages/ml/ModelRegistry';
import ABTesting      from './pages/ml/ABTesting';
import TrainingJobs   from './pages/ml/TrainingJobs';
import Evaluation     from './pages/ml/Evaluation';

// Platform
import Tenants        from './pages/platform/Tenants';
import AllUsers       from './pages/platform/Users';
import Subscriptions  from './pages/platform/Subscriptions';
import Approvals      from './pages/platform/Approvals';
import Marketplace    from './pages/platform/Marketplace';
import FeatureFlags   from './pages/platform/FeatureFlags';

// Security
import RBAC           from './pages/security/RBAC';
import SecurityEvents from './pages/security/SecurityEvents';
import Sessions       from './pages/security/Sessions';
import KeyRotation    from './pages/security/KeyRotation';
import AuditChain     from './pages/security/AuditChain';
import Watchlist      from './pages/security/Watchlist';
import ReviewQueue    from './pages/security/ReviewQueue';

// Compliance
import ComplianceDashboard from './pages/compliance/ComplianceDashboard';
import Consent        from './pages/compliance/Consent';
import LegalHolds     from './pages/compliance/LegalHolds';
import DataRetention  from './pages/compliance/DataRetention';
import EvidenceVault  from './pages/compliance/EvidenceVault';
import RegulatorExports from './pages/compliance/RegulatorExports';

// Operations
import Team           from './pages/operations/Team';
import AccessRequests from './pages/operations/AccessRequests';
import ScheduledJobs  from './pages/operations/ScheduledJobs';
import Incidents      from './pages/operations/Incidents';
import Workflows      from './pages/operations/Workflows';
import Notifications  from './pages/operations/Notifications';
import Announcements  from './pages/operations/Announcements';
import Changelog      from './pages/operations/Changelog';

// Analytics
import Usage          from './pages/analytics/Usage';
import Revenue        from './pages/analytics/Revenue';
import CostDashboard  from './pages/analytics/CostDashboard';
import TenantAnalytics from './pages/analytics/TenantAnalytics';

// Finance
import Payments       from './pages/finance/Payments';
import ERPConnections from './pages/finance/ERPConnections';
import DocGen         from './pages/finance/DocGen';
import MarketsOverview from './pages/finance/MarketsOverview';

// Settings
import SystemConfig   from './pages/settings/SystemConfig';
import KillSwitches   from './pages/settings/KillSwitches';

// Tools
import Compose         from './pages/tools/Compose';
import NotificationCenter from './pages/tools/NotificationCenter';

function AuthGuard({ children }: { children: React.ReactNode }) {
  const token = useAuthStore(s => s.token);
  if (!token) return <Navigate to="/login" replace />;
  return <>{children}</>;
}

// Inline TenantDetail to avoid creating 40 stub files
function TenantDetail() {
  const { id: tenantId } = useParams();

  const { data: detail, isLoading: dl } = useQuery({
    queryKey: ['tenant-detail', tenantId],
    queryFn:  () => adminApi.tenant(tenantId!),
    enabled:  !!tenantId,
  });

  if (dl) return <div style={{color:'var(--text-muted)',padding:24}}>Loading tenant...</div>;
  if (!detail) return <div style={{color:'var(--accent-red-text)',padding:24}}>Tenant not found</div>;

  return (
    <div>
      <div style={{display:'flex',alignItems:'center',gap:12,marginBottom:20}}>
        <div style={{fontFamily:'"Syne",sans-serif',fontSize:20,fontWeight:700,color:'var(--text-primary)'}}>{detail.name}</div>
        <Badge variant={detail.tier}>{detail.tier}</Badge>
        <Badge variant={detail.status}>{detail.status}</Badge>
      </div>

      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Users"         value={detail.user_count ?? '—'} />
        <MetricCard label="MRR"           value={detail.mrr_kes ? `KES ${Number(detail.mrr_kes).toLocaleString()}` : '—'} color="green" />
        <MetricCard label="API Today"     value={detail.api_calls_today ?? '—'} />
        <MetricCard label="Storage"       value={detail.storage_mb ? `${detail.storage_mb} MB` : '—'} />
      </div>

      {detail.users?.length > 0 && (
        <div className="card">
          <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:12}}>Users ({detail.users.length})</div>
          <DataTable
            data={detail.users}
            columns={[
              {key:'display_name', header:'Name',      type:'text'},
              {key:'email',        header:'Email',     type:'text'},
              {key:'status',       header:'Status',    type:'badge'},
              {key:'mfa_enabled',  header:'MFA',       type:'boolean'},
              {key:'last_login_at',header:'Last Login',type:'date'},
            ]}
          />
        </div>
      )}
    </div>
  );
}

export default function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Routes>
          <Route path="/login" element={<Login />} />
          <Route path="/set-password/:token" element={<SetPassword />} />
          <Route path="/" element={<AuthGuard><WorkstationLayout /></AuthGuard>}>
            {/* Senti Control Center Index */}
            <Route index element={<MyDay />} />
            
            {/* Dashboard / Analytics */}
            <Route path="analytics/dashboard" element={<Dashboard />} />
            
            {/* Infrastructure */}
            <Route path="infrastructure/nodes"      element={<NodeRegistry />} />
            <Route path="infrastructure/health"     element={<ServiceHealth />} />
            <Route path="infrastructure/deployments"element={<div style={{color:'var(--text-muted)',padding:24}}>Deployments — coming in next phase</div>} />
            <Route path="infrastructure/providers"  element={<div style={{color:'var(--text-muted)',padding:24}}>Providers — see Node Registry for provider badges</div>} />
            <Route path="infrastructure/alerts"     element={<div style={{color:'var(--text-muted)',padding:24}}>Alerts — see Incidents for active incident management</div>} />
            <Route path="infrastructure/kafka"      element={<KafkaConsole />} />
            <Route path="infrastructure/database"   element={<DatabaseConsole />} />
            
            {/* ML */}
            <Route path="ml/models"     element={<ModelRegistry />} />
            <Route path="ml/ab-testing" element={<ABTesting />} />
            <Route path="ml/training"   element={<TrainingJobs />} />
            <Route path="ml/evaluation" element={<Evaluation />} />
            
            {/* Platform Feature Flags */}
            <Route path="platform/flags"         element={<FeatureFlags />} />
            <Route path="platform/tenants"       element={<Tenants />} />
            <Route path="platform/tenants/:id"   element={<TenantDetail />} />
            <Route path="platform/users"         element={<AllUsers />} />
            <Route path="platform/subscriptions" element={<Subscriptions />} />
            <Route path="platform/approvals"     element={<Approvals />} />
            <Route path="platform/marketplace"   element={<Marketplace />} />
            
            {/* Security */}
            <Route path="security/rbac"          element={<RBAC />} />
            <Route path="security/events"        element={<SecurityEvents />} />
            <Route path="security/sessions"      element={<Sessions />} />
            <Route path="security/key-rotation"  element={<KeyRotation />} />
            <Route path="security/audit-chain"   element={<AuditChain />} />
            <Route path="security/watchlist"     element={<Watchlist />} />
            <Route path="security/review-queue"  element={<ReviewQueue />} />
            
            {/* Compliance */}
            <Route path="compliance/dashboard"   element={<ComplianceDashboard />} />
            <Route path="compliance/consent"     element={<Consent />} />
            <Route path="compliance/legal-holds" element={<LegalHolds />} />
            <Route path="compliance/retention"   element={<DataRetention />} />
            <Route path="compliance/evidence"    element={<EvidenceVault />} />
            <Route path="compliance/exports"     element={<RegulatorExports />} />
            
            {/* Operations */}
            <Route path="operations/team"        element={<Team />} />
            <Route path="operations/access"      element={<AccessRequests />} />
            <Route path="operations/jobs"        element={<ScheduledJobs />} />
            <Route path="operations/incidents"   element={<Incidents />} />
            <Route path="operations/workflows"   element={<Workflows />} />
            <Route path="operations/notifications" element={<Notifications />} />
            <Route path="operations/announcements" element={<Announcements />} />
            <Route path="operations/changelog"   element={<Changelog />} />
            
            {/* Analytics Section */}
            <Route path="analytics/usage"        element={<Usage />} />
            <Route path="analytics/revenue"      element={<Revenue />} />
            <Route path="analytics/cost"         element={<CostDashboard />} />
            <Route path="analytics/tenants"      element={<TenantAnalytics />} />
            
            {/* Finance */}
            <Route path="finance/payments"       element={<Payments />} />
            <Route path="finance/erp"            element={<ERPConnections />} />
            <Route path="finance/docgen"         element={<DocGen />} />
            <Route path="finance/markets"        element={<MarketsOverview />} />
            
            {/* Settings */}
            <Route path="settings/config"        element={<SystemConfig />} />
            <Route path="settings/kill-switches" element={<KillSwitches />} />

            {/* Tools */}
            <Route path="tools/compose"          element={<Compose />} />
            <Route path="tools/notifications"    element={<NotificationCenter />} />

            {/* 404 */}
            <Route path="*" element={<Navigate to="/" replace />} />
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  );
}
