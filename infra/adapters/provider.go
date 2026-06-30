// infra/adapters/provider.go
// Provider adapter interface — every cloud implements this

package adapters

import (
	"context"
	"time"
)

type ProviderType string

const (
	ProviderAWS       ProviderType = "aws"
	ProviderGCP       ProviderType = "gcp"
	ProviderOracle    ProviderType = "oracle"
	ProviderHetzner   ProviderType = "hetzner"
	ProviderDO        ProviderType = "digitalocean"
	ProviderHFSpaces  ProviderType = "hf_spaces"
	ProviderOnPrem    ProviderType = "on_prem"
)

// Node represents a compute resource in any cloud.
type Node struct {
	NodeID       string            `json:"node_id"`
	ProviderID   string            `json:"provider_id"`
	ProviderType ProviderType      `json:"provider_type"`
	Name         string            `json:"name"`
	Role         string            `json:"role"`
	Region       string            `json:"region"`
	Zone         string            `json:"zone"`
	InstanceType string            `json:"instance_type"`
	Status       string            `json:"status"`   // running|stopped|terminated
	PublicIP     string            `json:"public_ip,omitempty"`
	PrivateIP    string            `json:"private_ip"`
	CPUCores     int               `json:"cpu_cores"`
	MemoryGiB    float64           `json:"memory_gib"`
	DiskGiB      float64           `json:"disk_gib"`
	Tags         map[string]string `json:"tags"`
	CostPerHrUSD float64           `json:"cost_per_hr_usd,omitempty"`
	LaunchedAt   time.Time         `json:"launched_at"`
}

// ProviderCost represents cloud spend for a time window.
type ProviderCost struct {
	ProviderType ProviderType `json:"provider_type"`
	TodayUSD     float64      `json:"today_usd"`
	MTDUSD       float64      `json:"mtd_usd"`
	ForecastUSD  float64      `json:"forecast_usd"`
	ByService    []ServiceCost `json:"by_service"`
}

type ServiceCost struct {
	Service  string  `json:"service"`
	CostUSD  float64 `json:"cost_usd"`
}

// ProviderAction represents a cloud-specific action.
type ProviderAction struct {
	Key         string `json:"key"`
	Label       string `json:"label"`
	Description string `json:"description"`
	Dangerous   bool   `json:"dangerous"`
}

// CloudProvider is the interface every adapter must implement.
type CloudProvider interface {
	// Metadata
	Type()   ProviderType
	Name()   string

	// Node management
	ListNodes(ctx context.Context)                 ([]Node, error)
	GetNode(ctx context.Context, nodeID string)    (Node, error)
	RestartNode(ctx context.Context, nodeID string) error
	ResizeNode(ctx context.Context, nodeID, size string) error
	GetNodeLogs(ctx context.Context, nodeID string, lines int) (string, error)

	// Cost
	GetCost(ctx context.Context) (ProviderCost, error)

	// Provider-specific actions
	AvailableActions() []ProviderAction
	ExecuteAction(ctx context.Context, nodeID, action string, params map[string]string) (string, error)

	// Health
	TestConnection(ctx context.Context) (bool, error)
}
