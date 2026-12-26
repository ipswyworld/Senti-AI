// frontend/apps/superadmin/src/App.tsx

import React, { Suspense, useEffect } from 'react';
import { BrowserRouter, Routes, Route, Navigate, useParams, useLocation } from 'react-router-dom';
import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { queryClient } from './lib/queryClient';
import { useAuthStore } from './stores/authStore';
import { WorkstationLayout } from './layouts/WorkstationLayout';
import { adminApi, track } from './lib/api';

// Phase 2 (infra roadmap): real page-view tracking, the proof-of-pattern call site for the
// new analytics pipeline (lib/api.ts::track -> POST /api/v2/analytics/track -> Kafka ->
// kafka_event_log). Mounted once below, inside <BrowserRouter> so useLocation() sees every
// real route change.
function PageViewTracker() {
  const location = useLocation();
  useEffect(() => {
    track('page_view', { path: location.pathname });
  }, [location.pathname]);
  return null;
}

// Common Components
import { Badge } from './components/common/DataTable';
import { MetricCard } from './components/common/MetricCard';
import { DataTable } from './components/common/DataTable';

// Route-based code splitting: every routed page below is a separate
// chunk, only fetched when its route is actually visited, instead of
// all ~55 pages loading up-front in the main bundle. Non-page imports
// (layouts, stores, common components, router setup) stay static.
const SetPassword = React.lazy(() => import('./pages/SetPassword'));

// Pages
const Login       = React.lazy(() => import('./pages/Login'));
const Dashboard   = React.lazy(() => import('./pages/Dashboard'));
const MyDay       = React.lazy(() => import('./pages/MyDay'));
const AccountSecurity = React.lazy(() => import('./pages/Security'));

// Infrastructure
const NodeRegistry   = React.lazy(() => import('./pages/infrastructure/NodeRegistry'));
const ServiceHealth  = React.lazy(() => import('./pages/infrastructure/ServiceHealth'));
const KafkaConsole   = React.lazy(() => import('./pages/infrastructure/KafkaConsole'));
const DatabaseConsole = React.lazy(() => import('./pages/infrastructure/DatabaseConsole'));
const Deployments    = React.lazy(() => import('./pages/infrastructure/Deployments'));
const Providers      = React.lazy(() => import('./pages/infrastructure/Providers'));
const InfraAlerts    = React.lazy(() => import('./pages/infrastructure/Alerts'));

// ML
const ModelRegistry  = React.lazy(() => import('./pages/ml/ModelRegistry'));
const ABTesting      = React.lazy(() => import('./pages/ml/ABTesting'));
const TrainingJobs   = React.lazy(() => import('./pages/ml/TrainingJobs'));
const Evaluation     = React.lazy(() => import('./pages/ml/Evaluation'));

// Platform
const Tenants        = React.lazy(() => import('./pages/platform/Tenants'));
const AllUsers       = React.lazy(() => import('./pages/platform/Users'));
const Subscriptions  = React.lazy(() => import('./pages/platform/Subscriptions'));
const Approvals      = React.lazy(() => import('./pages/platform/Approvals'));
const Marketplace    = React.lazy(() => import('./pages/platform/Marketplace'));
const FeatureFlags   = React.lazy(() => import('./pages/platform/FeatureFlags'));

// Security
const RBAC           = React.lazy(() => import('./pages/security/RBAC'));
const SecurityEvents = React.lazy(() => import('./pages/security/SecurityEvents'));
const Sessions       = React.lazy(() => import('./pages/security/Sessions'));
const KeyRotation    = React.lazy(() => import('./pages/security/KeyRotation'));
const AuditChain     = React.lazy(() => import('./pages/security/AuditChain'));
const Watchlist      = React.lazy(() => import('./pages/security/Watchlist'));
const ReviewQueue    = React.lazy(() => import('./pages/security/ReviewQueue'));

// Company Memory
const CompanyMemory  = React.lazy(() => import('./pages/CompanyMemory'));

// Compliance
const ComplianceDashboard = React.lazy(() => import('./pages/compliance/ComplianceDashboard'));
const Consent        = React.lazy(() => import('./pages/compliance/Consent'));
const LegalHolds     = React.lazy(() => import('./pages/compliance/LegalHolds'));
const DataRetention  = React.lazy(() => import('./pages/compliance/DataRetention'));
const EvidenceVault  = React.lazy(() => import('./pages/compliance/EvidenceVault'));
const RegulatorExports = React.lazy(() => import('./pages/compliance/RegulatorExports'));

// Operations
const Team           = React.lazy(() => import('./pages/operations/Team'));
const AccessRequests = React.lazy(() => import('./pages/operations/AccessRequests'));
const ScheduledJobs  = React.lazy(() => import('./pages/operations/ScheduledJobs'));
const Incidents      = React.lazy(() => import('./pages/operations/Incidents'));
const Workflows      = React.lazy(() => import('./pages/operations/Workflows'));
const Notifications  = React.lazy(() => import('./pages/operations/Notifications'));
const Announcements  = React.lazy(() => import('./pages/operations/Announcements'));
const Changelog      = React.lazy(() => import('./pages/operations/Changelog'));

// Command centre
const Connectors = React.lazy(() => import('./pages/command/Connectors'));
const Releases = React.lazy(() => import('./pages/command/Releases'));
const Roadmap = React.lazy(() => import('./pages/command/Roadmap'));
const Support = React.lazy(() => import('./pages/command/Support'));
const DataQuality = React.lazy(() => import('./pages/command/DataQuality'));
const AiQuality = React.lazy(() => import('./pages/command/AiQuality'));
const FinancialIntelligence = React.lazy(() => import('./pages/command/FinancialIntelligence'));
const TrustScores = React.lazy(() => import('./pages/command/TrustScores'));
const Topology = React.lazy(() => import('./pages/command/Topology'));

// Analytics
const Usage          = React.lazy(() => import('./pages/analytics/Usage'));
const Revenue        = React.lazy(() => import('./pages/analytics/Revenue'));
const CostDashboard  = React.lazy(() => import('./pages/analytics/CostDashboard'));
const TenantAnalytics = React.lazy(() => import('./pages/analytics/TenantAnalytics'));

// Finance
const Payments       = React.lazy(() => import('./pages/finance/Payments'));
const ERPConnections = React.lazy(() => import('./pages/finance/ERPConnections'));
const DocGen         = React.lazy(() => import('./pages/finance/DocGen'));
const MarketsOverview = React.lazy(() => import('./pages/finance/MarketsOverview'));
const BranchRollup    = React.lazy(() => import('./pages/finance/BranchRollup'));

// Settings
const SystemConfig   = React.lazy(() => import('./pages/settings/SystemConfig'));
const KillSwitches   = React.lazy(() => import('./pages/settings/KillSwitches'));

// Tools
const Compose         = React.lazy(() => import('./pages/tools/Compose'));
const NotificationCenter = React.lazy(() => import('./pages/tools/NotificationCenter'));

// Minimal, self-contained loading fallback shown while a route chunk is
// still downloading - doesn't depend on WorkstationLayout's own
// injected <style> (that layout may not have mounted yet, e.g. while
// the Login chunk itself is loading), so its keyframe is defined here.
function PageLoader() {
  return (
    <div style={{
      display: 'flex', alignItems: 'center', justifyContent: 'center',
      minHeight: '60vh', color: 'var(--text-muted)', fontSize: 12, fontFamily: 'Inter,sans-serif',
    }}>
      <style>{`@keyframes page-loader-spin{to{transform:rotate(360deg)}}`}</style>
      <div style={{
        width: 22, height: 22, borderRadius: '50%',
        border: '2px solid var(--border-color)', borderTopColor: '#3B7FFF',
        animation: 'page-loader-spin 0.7s linear infinite',
      }} />
    </div>
  );
}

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
        <PageViewTracker />
        <Suspense fallback={<PageLoader />}>
        <Routes>
          <Route path="/login" element={<Login />} />
          <Route path="/set-password/:token" element={<SetPassword />} />
          <Route path="/" element={<AuthGuard><WorkstationLayout /></AuthGuard>}>
            {/* Senti Control Center Index */}
            <Route index element={<MyDay />} />
            <Route path="account/security" element={<AccountSecurity />} />
            
            {/* Dashboard / Analytics */}
            <Route path="analytics/dashboard" element={<Dashboard />} />
            
            {/* Infrastructure */}
            <Route path="infrastructure/nodes"      element={<NodeRegistry />} />
            <Route path="infrastructure/health"     element={<ServiceHealth />} />
            <Route path="infrastructure/deployments"element={<Deployments />} />
            <Route path="infrastructure/providers"  element={<Providers />} />
            <Route path="infrastructure/alerts"     element={<InfraAlerts />} />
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

            {/* Company Memory */}
            <Route path="company-memory"         element={<CompanyMemory />} />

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
            
            {/* Command centre */}
            <Route path="command/connectors" element={<Connectors />} />
            <Route path="command/releases" element={<Releases />} />
            <Route path="command/roadmap" element={<Roadmap />} />
            <Route path="command/support" element={<Support />} />
            <Route path="command/data-quality" element={<DataQuality />} />
            <Route path="command/ai-quality" element={<AiQuality />} />
            <Route path="command/financial-intelligence" element={<FinancialIntelligence />} />
            <Route path="command/trust" element={<TrustScores />} />
            <Route path="command/topology" element={<Topology />} />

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
            <Route path="finance/branches"       element={<BranchRollup />} />
            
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
        </Suspense>
      </BrowserRouter>
    </QueryClientProvider>
  );
}
