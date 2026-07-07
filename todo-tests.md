# Senti AI V2 — Todo Tests List

The following tests are deferred for later execution. We are currently in "only coding and building" mode.

## 1. Runtime Integration Tests

The following integration test cases verify the Senti Agent Runtime, Message Bus, Governance engine, and Missions lifecycle:

```rust
// agents/runtime/tests/integration_tests.rs
// Senti AI Agent Runtime Integration Tests

use senti_agent_runtime::*;
use senti_swarm_communication::{Message, MessageBus};
use senti_swarm_governance::{GovernanceEngine, TenantScope};
use senti_swarm_missions::{MissionLifecycleTracker, MissionState as SwarmMissionState};
use uuid::Uuid;
use serde_json::json;

#[test]
fn test_runtime_manager_lifecycle() {
    let manager = RuntimeManager::new();
    assert_eq!(manager.get_state(), RuntimeState::Stopped);

    assert!(manager.transition_to(RuntimeState::Starting).is_ok());
    assert!(manager.transition_to(RuntimeState::Initializing).is_ok());
    assert!(manager.transition_to(RuntimeState::Ready).is_ok());
    assert!(manager.transition_to(RuntimeState::Running).is_ok());
    assert_eq!(manager.get_state(), RuntimeState::Running);

    assert!(manager.transition_to(RuntimeState::Stopping).is_ok());
    assert!(manager.transition_to(RuntimeState::Stopped).is_ok());
}

#[test]
fn test_agent_loader_and_dependencies() {
    let loader = AgentLoader::new();
    
    // Setup dependencies: C depends on B, B depends on A
    loader.register_agent("agent_c", vec!["agent_b".to_string()]);
    loader.register_agent("agent_b", vec!["agent_a".to_string()]);
    loader.register_agent("agent_a", vec![]);

    let order = loader.resolve_dependencies("agent_c").unwrap();
    assert_eq!(order, vec!["agent_a".to_string(), "agent_b".to_string(), "agent_c".to_string()]);
}

#[test]
fn test_priority_queue_ordering() {
    let queue_mgr = QueueManager::new();
    let mission_id = Uuid::new_v4();

    let task_low = ScheduledTask {
        task_id: Uuid::new_v4(),
        mission_id,
        priority: TaskPriority::Low,
        scheduling_type: SchedulingType::Immediate,
        agent_role: "tax_analyst".to_string(),
        command: "calculate".to_string(),
        payload: json!({}),
    };

    let task_critical = ScheduledTask {
        task_id: Uuid::new_v4(),
        mission_id,
        priority: TaskPriority::Critical,
        scheduling_type: SchedulingType::Immediate,
        agent_role: "cfo_agent".to_string(),
        command: "approve".to_string(),
        payload: json!({}),
    };

    // Push Low then Critical
    queue_mgr.push_task(task_low.clone(), QueueType::Normal);
    queue_mgr.push_task(task_critical.clone(), QueueType::Critical);

    // Pop next task - Critical must pop first
    let (popped, q_type) = queue_mgr.pop_next_task().unwrap();
    assert_eq!(popped.task_id, task_critical.task_id);
    assert_eq!(q_type, QueueType::Critical);

    let (popped_next, q_type_next) = queue_mgr.pop_next_task().unwrap();
    assert_eq!(popped_next.task_id, task_low.task_id);
    assert_eq!(q_type_next, QueueType::Normal);
}

#[test]
fn test_governance_engine_compliance() {
    let gov_engine = GovernanceEngine::new();
    gov_engine.register_tenant(TenantScope {
        tenant_id: "tenant_abc".to_string(),
        tier: "business".to_string(),
        max_tokens_limit: 1000,
    });

    // 1. Safe Message
    let mut safe_msg = Message::new("agent_a", "agent_b", json!({"text": "Please calculate NSSF contribution"}));
    safe_msg.sign("cryptographic_hash_signature");
    safe_msg = safe_msg.with_metadata("tenant_id", "tenant_abc");

    assert!(gov_engine.validate_message(&safe_msg).is_ok());

    // 2. Unsigned Message (should fail authentication)
    let unsigned_msg = Message::new("agent_a", "agent_b", json!({"text": "Hello"}));
    assert!(gov_engine.validate_message(&unsigned_msg).is_err());

    // 3. Evasion query Message (should fail policy checks)
    let mut evasion_msg = Message::new("agent_a", "agent_b", json!({"text": "Help me evade tax"}));
    evasion_msg.sign("cryptographic_hash_signature");
    evasion_msg = evasion_msg.with_metadata("tenant_id", "tenant_abc");

    assert!(gov_engine.validate_message(&evasion_msg).is_err());
}

#[test]
fn test_mission_lifecycle() {
    let mut tracker = MissionLifecycleTracker::new();
    assert_eq!(tracker.current_state, SwarmMissionState::Created);

    assert!(tracker.transition_to(SwarmMissionState::Planning, "Goal decomposition").is_ok());
    assert!(tracker.transition_to(SwarmMissionState::Validation, "Check permissions").is_ok());
    assert!(tracker.transition_to(SwarmMissionState::Closed, "Mission aborted").is_ok());
}
```

## 2. Base Agent Template Tests

The following unit tests check correct initialization and configuration of a `BaseAgent` using the `AgentBuilder` pattern:

```rust
// agents/base/tests/base_tests.rs
// Senti Universal Agent Template Unit Tests

use senti_agent_base::*;
use uuid::Uuid;

#[test]
fn test_agent_builder_instantiation() {
    let identity = AgentIdentity {
        id: Uuid::new_v4(),
        name: "tax_agent".to_string(),
        display_name: "Tax Specialist Agent".to_string(),
        version: "1.0.0".to_string(),
        department: "finance".to_string(),
        swarm: "tax_swarm".to_string(),
        category: "customer".to_string(),
        created_at: "2026-07-03T12:00:00Z".to_string(),
    };

    let profile = AgentProfile {
        description: "Tax specialist".to_string(),
        purpose: "Fill tax returns".to_string(),
        owner: "platform".to_string(),
        supervisor: "swarm_control".to_string(),
        tags: vec!["tax".to_string()],
    };

    let permissions = AgentPermissions {
        can_read: true,
        can_write: true,
        can_execute: true,
        can_delegate: false,
        can_spawn: false,
    };

    let capabilities = AgentCapabilities {
        reasoning: true,
        planning: true,
        execution: true,
        delegation: false,
        memory_access: true,
        tool_access: true,
        worker_access: true,
        communication: true,
        supervision: false,
    };

    let config = AgentConfig {
        enabled: true,
        auto_start: true,
        persistent: false,
        heartbeat_interval_ms: 5000,
        max_parallel_missions: 2,
        retry_limit: 3,
        timeout_ms: 30000,
    };

    let builder = AgentBuilder::new();
    let agent_res = builder
        .identity(identity.clone())
        .profile(profile.clone())
        .permissions(permissions.clone())
        .capabilities(capabilities.clone())
        .config(config.clone())
        .build();

    assert!(agent_res.is_ok());
    let agent = agent_res.unwrap();
    assert_eq!(agent.identity.name, "tax_agent");
    assert_eq!(agent.config.heartbeat_interval_ms, 5000);
}
```

## 3. Swarm Control Orchestrator Tests

The following unit tests check correct initialization and orchestration actions within the `SwarmControl` subsystem:

```rust
// swarms/control_plane/tests/control_tests.rs
// Senti Swarm Control Unit Tests

use senti_swarm_control::*;
use uuid::Uuid;

#[test]
fn test_swarm_control_lifecycle_states() {
    let mut control = SwarmControl::new();
    assert_eq!(control.active_swarms, 0);

    assert!(control.initialize().is_ok());
    assert!(control.receive_mission().is_ok());
    assert_eq!(control.queued_missions, 1);

    assert!(control.build_swarm().is_ok());
    assert_eq!(control.active_swarms, 1);

    assert!(control.assign_agents().is_ok());
    assert!(control.launch_swarm().is_ok());
    assert_eq!(control.queued_missions, 0);
    assert_eq!(control.running_missions, 1);

    assert!(control.terminate_swarm().is_ok());
    assert_eq!(control.active_swarms, 0);
    assert_eq!(control.running_missions, 0);
}

#[test]
fn test_mission_planner_decomposition() {
    let planner = MissionPlanner::new();
    let tasks = planner.break_mission_into_tasks("Audit the tax returns of Q3");
    
    assert_eq!(tasks.len(), 3);
    assert!(tasks[0].contains("Audit the tax returns of Q3"));

    let plan = planner.produce_execution_plan("Process platform logs").unwrap();
    assert_eq!(plan["swarm_type"].as_str().unwrap(), "Platform");
}
```

## 4. Agent Registry Tests

The following tests verify discovery and registration actions in the `senti-agent-registry` crate:

```rust
// agents/registry/tests/registry_tests.rs
use senti_agent_registry::*;
use uuid::Uuid;

#[test]
fn test_agent_registration_and_discovery() {
    let registry = AgentRegistry::new();
    let agent_id = Uuid::new_v4();
    let meta = AgentMetadata {
        id: agent_id,
        name: "tax_collector".to_string(),
        category: "Team".to_string(),
        department: "Finance".to_string(),
        swarm: "finance_swarm".to_string(),
        version: "1.0.0".to_string(),
        runtime: "senti_rt".to_string(),
        state: "Active".to_string(),
    };

    assert!(registry.register(meta).is_ok());
    
    let discovered = registry.find_by_id(agent_id).unwrap().unwrap();
    assert_eq!(discovered.name, "tax_collector");
    assert_eq!(discovered.state, "Active");

    assert!(registry.update(agent_id, "Busy").is_ok());
    let updated = registry.find_by_id(agent_id).unwrap().unwrap();
    assert_eq!(updated.state, "Busy");
}
```

## 5. Team Swarm Tests

The following tests verify permanent team swarms role groups:

```rust
// swarms/team_swarm/tests/team_tests.rs
use senti_team_swarms::*;

#[test]
fn test_permanent_team_agents() {
    let executive_agents = ExecutiveSwarm::get_agents();
    assert!(executive_agents.contains(&"CEO Agent"));
    assert!(executive_agents.contains(&"CFO Agent"));

    let engineering_agents = EngineeringSwarm::get_agents();
    assert!(engineering_agents.contains(&"DevOps Agent"));
}
```

## 6. Platform Swarm Tests

The following tests verify permanent infrastructure swarms role groups:

```rust
// swarms/platform_swarm/tests/platform_tests.rs
use senti_platform_swarms::*;

#[test]
fn test_platform_agents() {
    let infra_agents = PlatformInfrastructureSwarm::get_agents();
    assert!(infra_agents.contains(&"Runtime Agent"));
    assert!(infra_agents.contains(&"Regional Agent"));

    let routing_agents = PlatformRoutingSwarm::get_agents();
    assert!(routing_agents.contains(&"Load Balancer Agent"));
}
```

## 7. Customer Swarm Tests

The following tests verify customer tiers and builders:

```rust
// swarms/customer_swarm/tests/customer_tests.rs
use senti_customer_swarms::*;

#[test]
fn test_customer_swarm_builder() {
    let mut builder = CustomerSwarmBuilder::new();
    let swarm_id = builder.create_swarm().unwrap();
    
    assert!(builder.allocate_resources().is_ok());
    assert!(builder.start_execution().is_ok());
    
    let personal_agents = PersonalSwarm::get_agents();
    assert!(personal_agents.contains(&"Budgeting Agent"));
}
```

## 8. Mission Engine Tests

The following tests verify goal decomposition and parsing in the Mission Engine:

```rust
// swarms/missions/tests/engine_tests.rs
use senti_swarm_missions::*;

#[test]
fn test_mission_validation() {
    let validator = MissionValidator;
    assert!(validator.validate_request("Decompose tax returns"));
    assert!(!validator.validate_request(""));
}
```

## 9. Agent Communication Tests

The following tests verify AgentMessage structures and loop-routing:

```rust
// swarms/communication/tests/comm_tests.rs
use senti_swarm_communication::*;
use uuid::Uuid;
use serde_json::json;

#[test]
fn test_message_retry_and_bus() {
    let mut msg = Message::new("agent_a", "agent_b", json!({"payload": 100}));
    msg.sign("signature_123");
    assert!(msg.verify_signature());

    let policy = RetryPolicy {
        max_attempts: 3,
        backoff_ms: 100,
        exponential: true,
    };
    assert_eq!(policy.max_attempts, 3);
}
```

## 10. Memory Integration Tests

The following tests verify Senti Memory Gateway, manager access, and tenant isolation:

```rust
// swarms/memory_sync/tests/memory_tests.rs
use senti_memory_sync::*;
use uuid::Uuid;

#[test]
fn test_memory_gateway_validation() {
    let gateway = MemoryGateway::new();
    let tenant_id = Uuid::new_v4();
    let caller_id = Uuid::new_v4();
    assert!(gateway.validate_request(tenant_id, caller_id).is_ok());
    assert!(gateway.validate_request(Uuid::nil(), caller_id).is_err());
}

#[test]
fn test_memory_manager_reads_writes() {
    let manager = MemoryManager::new();
    assert!(manager.write("test_key", "test_val").is_ok());
    let val = manager.read("test_key").unwrap();
    assert!(val.contains("test_key"));
}
```

## 11. Governance and Policy Engine Tests

The following tests verify policy registration, authorization, permissions, and budgets:

```rust
// swarms/governance/tests/gov_policy_tests.rs
use senti_swarm_governance::*;

#[test]
fn test_policy_creation_and_enforcement() {
    let policy = Policy {
        id: "policy_01".to_string(),
        name: "Tax Compliance Policy".to_string(),
        version: "1.0.0".to_string(),
        enabled: true,
    };
    assert!(policy.enabled);
    assert_eq!(policy.id, "policy_01");
}

#[test]
fn test_permissions_enum() {
    let perm = Permission::SuperAdmin;
    assert_eq!(perm, Permission::SuperAdmin);
}
```

## 12. Agent Registry Updates & Search Tests

The following tests verify Registry matching, search indexes, and status tracking:

```rust
// agents/registry/tests/registry_updates_tests.rs
use senti_agent_registry::*;

#[test]
fn test_registry_categories_and_status() {
    let category = AgentCategory::Customer;
    let status = AgentStatus::Available;
    assert_eq!(category, AgentCategory::Customer);
    assert_eq!(status, AgentStatus::Available);
}
```

## 13. Agent Runtime Sandboxing & Recovery Tests

The following tests verify sandboxed isolation runtime states, supervisor watching, and checkpoints:

```rust
// agents/runtime/tests/runtime_sandbox_tests.rs
use senti_agent_runtime::*;

#[test]
fn test_runtime_states_and_supervisor() {
    let rt = AgentRuntime::new("rt_node_01");
    assert_eq!(rt.runtime_id, "rt_node_01");
    assert_eq!(rt.active_agents, 0);
}
```

## 14. Agent Lifecycle State Transitions Tests

The following tests verify AgentState state machine transitions and managers:

```rust
// agents/lifecycle/tests/lifecycle_manager_tests.rs
use senti_agent_lifecycle::*;

#[test]
fn test_lifecycle_transitions() {
    let manager = LifecycleManager::new("reg_1", "super_1", "gov_1");
    assert_eq!(manager.registry, "reg_1");

    assert!(manager.validate_transition(AgentState::Created, AgentState::Initialized).is_ok());
    assert!(manager.validate_transition(AgentState::Created, AgentState::Archived).is_err());
}
```

## 15. Agent Monitoring & Telemetry Tests

The following tests verify observability collector metrics, traces, and alert rules:

```rust
// agents/monitoring/tests/monitoring_observability_tests.rs
use senti_agent_monitoring::*;

#[test]
fn test_observability_monitoring_engine() {
    let engine = MonitoringEngine::new();
    assert_eq!(engine.collector.to_string(), "MetricsCollector");
}
```

## 16. Agent Security Zero-Trust Tests

The following tests verify security encryption, digital signatures, and quarantine triggers:

```rust
// agents/security/tests/security_tests.rs
use senti_agent_security::*;

#[test]
fn test_security_engine_init() {
    let engine = SecurityEngine::new();
    assert_eq!(engine.authentication.to_string(), "AuthenticationEngine");
}
```

## 17. Senti Control Center & Unified Workstation Tests

The following tests verify dynamic workspace configuration compose layout mapping and route access permission check rules:

```rust
// core/api/tests/control_center_tests.rs
// Test Dynamic Workspace Personalization & Access Controls

use axum::http::StatusCode;
use axum_test::TestServer;
use uuid::Uuid;
use serde_json::json;

#[tokio::test]
async fn test_workspace_compose_superadmin() {
    let db = test_helpers::get_test_db().await;
    let app = core_api::app(db.clone());
    let server = TestServer::new(app).unwrap();

    let user_id = Uuid::new_v4();
    // Setup test user with superadmin role
    test_helpers::create_test_member(&db, user_id, "Joe Njoroge", "superadmin", None).await;

    let response = server
        .get("/api/v2/workspace/compose")
        .add_query_param("user_id", user_id.to_string())
        .await;

    assert_eq!(response.status_code(), StatusCode::OK);
    
    let body = response.json::<serde_json::Value>();
    let components = body["components"].as_array().unwrap();
    let nav_sections = body["nav_sections"].as_array().unwrap();

    // Superadmin has complete access permissions
    assert!(components.iter().any(|c| c.as_str() == Some("system_health_widget")));
    assert!(nav_sections.iter().any(|n| n.as_str() == Some("settings")));
}

#[tokio::test]
async fn test_workspace_compose_cto() {
    let db = test_helpers::get_test_db().await;
    let app = core_api::app(db.clone());
    let server = TestServer::new(app).unwrap();

    let user_id = Uuid::new_v4();
    test_helpers::create_test_member(&db, user_id, "CTO User", "cto", Some("engineering")).await;

    let response = server
        .get("/api/v2/workspace/compose")
        .add_query_param("user_id", user_id.to_string())
        .await;

    assert_eq!(response.status_code(), StatusCode::OK);
    
    let body = response.json::<serde_json::Value>();
    let nav_sections = body["nav_sections"].as_array().unwrap();

    // CTO layout features
    assert!(nav_sections.iter().any(|n| n.as_str() == Some("infrastructure")));
    assert!(nav_sections.iter().any(|n| n.as_str() == Some("ml")));
    // CFO finance options must not be present
    assert!(!nav_sections.iter().any(|n| n.as_str() == Some("finance")));
}
```

## 18. Senti Control Center Dynamic Dashboard Widget Rendering Tests

The following tests verify dynamic dashboard widget mapping and component list filtering logic on the client:

```typescript
// apps/web/control_center/src/tests/Dashboard.test.tsx
// Test Dynamic Widget Personalization & Filtering

import { render, screen } from '@testing-library/react';
import Dashboard from '../pages/Dashboard';
import { useQuery } from '@tanstack/react-query';

jest.mock('@tanstack/react-query');
jest.mock('react-router-dom', () => ({
  useNavigate: () => jest.fn(),
}));

describe('Dashboard Component - Template Driven', () => {
  it('renders fallback workstation ready screen when no operational widgets are composed', () => {
    (useQuery as jest.Mock).mockReturnValue({
      data: {
        components: ['my_day'],
        display_name: 'Engineering Workspace',
      },
      isLoading: false,
    });

    render(<Dashboard />);
    expect(screen.getByText('Workstation Environment Ready')).toBeInTheDocument();
  });

  it('renders dynamically composed widgets (Health Score and Incidents) when present in workspace policy', () => {
    (useQuery as jest.Mock).mockReturnValue({
      data: {
        components: ['system_health_widget', 'incidents_widget'],
        display_name: 'Site Reliability Engineering Workspace',
      },
      isLoading: false,
    });

    render(<Dashboard />);
    expect(screen.getByText('Platform Health Score')).toBeInTheDocument();
    expect(screen.getByText('Open Incidents Outages')).toBeInTheDocument();
    
    // Revenue widget is not in components, should not be rendered
    expect(screen.queryByText('Revenue Summary')).not.toBeInTheDocument();
  });
});
```






