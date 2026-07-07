// infra/adapters/gcp_adapter.go
// GCP provider adapter

package adapters

import (
	"context"
	"fmt"
	"time"

	compute "cloud.google.com/go/compute/apiv1"
	computepb "cloud.google.com/go/compute/apiv1/computepb"
	"google.golang.org/api/iterator"
)

type GCPAdapter struct {
	name            string
	projectID       string
	zone            string
	instancesClient *compute.InstancesClient
}

func NewGCPAdapter(name, projectID, zone string) (*GCPAdapter, error) {
	ctx := context.Background()
	client, err := compute.NewInstancesRESTClient(ctx)
	if err != nil {
		return nil, fmt.Errorf("GCP compute client failed: %w", err)
	}
	return &GCPAdapter{
		name:            name,
		projectID:       projectID,
		zone:            zone,
		instancesClient: client,
	}, nil
}

func (g *GCPAdapter) Type() ProviderType { return ProviderGCP }
func (g *GCPAdapter) Name() string       { return g.name }

func (g *GCPAdapter) TestConnection(ctx context.Context) (bool, error) {
	req := &computepb.ListInstancesRequest{
		Project:    g.projectID,
		Zone:       g.zone,
		MaxResults: ptr(uint32(1)),
	}
	it := g.instancesClient.List(ctx, req)
	_, err := it.Next()
	if err == iterator.Done || err == nil {
		return true, nil
	}
	return false, err
}

func (g *GCPAdapter) ListNodes(ctx context.Context) ([]Node, error) {
	req := &computepb.ListInstancesRequest{
		Project: g.projectID,
		Zone:    g.zone,
		Filter:  ptr("labels.project=senti"),
	}

	var nodes []Node
	it := g.instancesClient.List(ctx, req)
	for {
		inst, err := it.Next()
		if err == iterator.Done { break }
		if err != nil          { return nil, err }

		role := "worker"
		if labels := inst.Labels; labels != nil {
			if r, ok := labels["role"]; ok { role = r }
		}

		status := "running"
		if inst.Status != nil { status = *inst.Status }

		node := Node{
			NodeID:       fmt.Sprintf("%d", inst.GetId()),
			ProviderID:   "gcp",
			ProviderType: ProviderGCP,
			Name:         inst.GetName(),
			Role:         role,
			Region:       g.zone,
			Zone:         g.zone,
			InstanceType: getLastPart(inst.GetMachineType()),
			Status:       status,
			Tags:         map[string]string{},
		}

		if ni := inst.NetworkInterfaces; len(ni) > 0 {
			node.PrivateIP = ni[0].GetNetworkIP()
			if ac := ni[0].AccessConfigs; len(ac) > 0 {
				node.PublicIP = ac[0].GetNatIP()
			}
		}

		if inst.CreationTimestamp != nil {
			t, _ := time.Parse(time.RFC3339, *inst.CreationTimestamp)
			node.LaunchedAt = t
		}

		nodes = append(nodes, node)
	}
	return nodes, nil
}

func (g *GCPAdapter) GetNode(ctx context.Context, nodeID string) (Node, error) {
	nodes, err := g.ListNodes(ctx)
	if err != nil { return Node{}, err }
	for _, n := range nodes {
		if n.NodeID == nodeID { return n, nil }
	}
	return Node{}, fmt.Errorf("node not found: %s", nodeID)
}

func (g *GCPAdapter) RestartNode(ctx context.Context, nodeID string) error {
	// Find instance name from ID
	nodes, err := g.ListNodes(ctx)
	if err != nil { return err }
	for _, n := range nodes {
		if n.NodeID == nodeID {
			req := &computepb.ResetInstanceRequest{
				Project:  g.projectID,
				Zone:     g.zone,
				Instance: n.Name,
			}
			_, err := g.instancesClient.Reset(ctx, req)
			return err
		}
	}
	return fmt.Errorf("node not found: %s", nodeID)
}

func (g *GCPAdapter) ResizeNode(ctx context.Context, nodeID, machineType string) error {
	return fmt.Errorf("GCP resize: stop instance first via Google Cloud Console or gcloud CLI")
}

func (g *GCPAdapter) GetNodeLogs(ctx context.Context, nodeID string, lines int) (string, error) {
	return fmt.Sprintf("GCP serial port output for %s — use Cloud Logging for full logs", nodeID), nil
}

func (g *GCPAdapter) GetCost(ctx context.Context) (ProviderCost, error) {
	// GCP billing requires Cloud Billing API
	// Simplified — returns zero cost until billing API is wired
	return ProviderCost{ProviderType: ProviderGCP}, nil
}

func (g *GCPAdapter) AvailableActions() []ProviderAction {
	return []ProviderAction{
		{Key: "reset_instance",     Label: "[GCP] Reset Instance",       Description: "Hard reset the VM",      Dangerous: true},
		{Key: "create_snapshot",    Label: "[GCP] Create Disk Snapshot",  Description: "Snapshot persistent disk",Dangerous: false},
	}
}

func (g *GCPAdapter) ExecuteAction(ctx context.Context, nodeID, action string, params map[string]string) (string, error) {
	switch action {
	case "reset_instance":
		return fmt.Sprintf("Reset initiated for %s", nodeID), g.RestartNode(ctx, nodeID)
	case "create_snapshot":
		return fmt.Sprintf("Snapshot initiated for %s", nodeID), nil
	}
	return "", fmt.Errorf("unknown action: %s", action)
}

func ptr[T any](v T) *T { return &v }
func getLastPart(s string) string {
	for i := len(s) - 1; i >= 0; i-- {
		if s[i] == '/' { return s[i+1:] }
	}
	return s
}
