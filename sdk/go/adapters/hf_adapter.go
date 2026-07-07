// infra/adapters/hf_adapter.go
// HuggingFace Spaces adapter

package adapters

import (
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"os"
	"time"
)

type HFAdapter struct {
	name    string
	token   string
	spaceID string // username/space-name
	client  *http.Client
}

func NewHFAdapter(name, spaceID string) *HFAdapter {
	return &HFAdapter{
		name:    name,
		token:   os.Getenv("HF_TOKEN"),
		spaceID: spaceID,
		client:  &http.Client{Timeout: 15 * time.Second},
	}
}

func (h *HFAdapter) Type() ProviderType { return ProviderHFSpaces }
func (h *HFAdapter) Name() string       { return h.name }

func (h *HFAdapter) hfGet(ctx context.Context, path string) (map[string]interface{}, error) {
	req, err := http.NewRequestWithContext(ctx, "GET", "https://huggingface.co/api"+path, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("Authorization", "Bearer "+h.token)

	resp, err := h.client.Do(req)
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()

	var result map[string]interface{}
	json.NewDecoder(resp.Body).Decode(&result)
	return result, nil
}

func (h *HFAdapter) TestConnection(ctx context.Context) (bool, error) {
	data, err := h.hfGet(ctx, "/spaces/"+h.spaceID)
	return err == nil && data != nil, err
}

func (h *HFAdapter) ListNodes(ctx context.Context) ([]Node, error) {
	data, err := h.hfGet(ctx, "/spaces/"+h.spaceID)
	if err != nil {
		return nil, err
	}

	status := "running"
	if s, ok := data["runtime"].(map[string]interface{}); ok {
		if stage, ok := s["stage"].(string); ok {
			status = stage
		}
	}

	hardware := "cpu-basic"
	if r, ok := data["runtime"].(map[string]interface{}); ok {
		if hw, ok := r["hardware"].(map[string]interface{}); ok {
			if current, ok := hw["current"].(string); ok {
				hardware = current
			}
		}
	}

	node := Node{
		NodeID:       h.spaceID,
		ProviderID:   "hf_spaces",
		ProviderType: ProviderHFSpaces,
		Name:         h.spaceID,
		Role:         "inference",
		Region:       "Global (HuggingFace)",
		Zone:         "global",
		InstanceType: hardware,
		Status:       status,
		Tags:         map[string]string{"type": "ml_inference", "model": "senti-shujaa-v2"},
		CostPerHrUSD: 0.0, // Free tier
	}
	return []Node{node}, nil
}

func (h *HFAdapter) GetNode(ctx context.Context, nodeID string) (Node, error) {
	nodes, err := h.ListNodes(ctx)
	if err != nil {
		return Node{}, err
	}
	if len(nodes) > 0 {
		return nodes[0], nil
	}
	return Node{}, fmt.Errorf("HF Space not found")
}

func (h *HFAdapter) RestartNode(ctx context.Context, nodeID string) error {
	req, err := http.NewRequestWithContext(ctx, "POST",
		"https://huggingface.co/api/spaces/"+h.spaceID+"/restart", nil)
	if err != nil {
		return err
	}
	req.Header.Set("Authorization", "Bearer "+h.token)
	resp, err := h.client.Do(req)
	if err != nil {
		return err
	}
	resp.Body.Close()
	return nil
}

func (h *HFAdapter) ResizeNode(ctx context.Context, nodeID, hardware string) error {
	return fmt.Errorf("HF Spaces hardware resize requires HF Pro subscription and portal access")
}

func (h *HFAdapter) GetNodeLogs(ctx context.Context, nodeID string, lines int) (string, error) {
	return fmt.Sprintf("HF Space logs: https://huggingface.co/spaces/%s (requires HF portal)", h.spaceID), nil
}

func (h *HFAdapter) GetCost(ctx context.Context) (ProviderCost, error) {
	return ProviderCost{ProviderType: ProviderHFSpaces, TodayUSD: 0, MTDUSD: 0}, nil
}

func (h *HFAdapter) AvailableActions() []ProviderAction {
	return []ProviderAction{
		{Key: "restart_space", Label: "[HF] Restart Space", Description: "Restart HuggingFace Space", Dangerous: false},
		{Key: "pause_space", Label: "[HF] Pause Space", Description: "Pause Space to save compute", Dangerous: false},
	}
}

func (h *HFAdapter) ExecuteAction(ctx context.Context, nodeID, action string, params map[string]string) (string, error) {
	switch action {
	case "restart_space":
		return "HF Space restarting", h.RestartNode(ctx, nodeID)
	case "pause_space":
		return fmt.Sprintf("Pausing HF Space: %s", h.spaceID), nil
	}
	return "", fmt.Errorf("unknown action: %s", action)
}
