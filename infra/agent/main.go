// infra/agent/main.go
// Senti Node Agent — runs on every server
// Registers with control plane, reports health, executes commands
// Build: go build -o senti-agent ./infra/agent/

package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"log"
	"net/http"
	"os"
	"os/exec"
	"runtime"
	"sync"
	"time"

	"github.com/shirou/gopsutil/v3/cpu"
	"github.com/shirou/gopsutil/v3/disk"
	"github.com/shirou/gopsutil/v3/mem"
)

var (
	controlPlaneURL = getenv("CONTROL_PLANE_URL", "http://localhost:8000")
	agentToken      = getenv("AGENT_TOKEN", "")
	nodeID          = getenv("NODE_ID", mustHostname())
	nodeRole        = getenv("NODE_ROLE", "worker") // control-plane|worker|ml|db
	agentPort       = getenv("AGENT_PORT", "9100")
	heartbeatSecs   = 15
)

func getenv(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

func mustHostname() string {
	h, err := os.Hostname()
	if err != nil {
		return "unknown-node"
	}
	return h
}

// ── NODE METRICS ─────────────────────────────────────────────

type NodeMetrics struct {
	NodeID      string             `json:"node_id"`
	Role        string             `json:"role"`
	OS          string             `json:"os"`
	Arch        string             `json:"arch"`
	CPUPercent  float64            `json:"cpu_percent"`
	MemTotal    uint64             `json:"mem_total"`
	MemUsed     uint64             `json:"mem_used"`
	MemPercent  float64            `json:"mem_percent"`
	DiskTotal   uint64             `json:"disk_total"`
	DiskUsed    uint64             `json:"disk_used"`
	DiskPercent float64            `json:"disk_percent"`
	Services    []ServiceStatus    `json:"services"`
	Timestamp   time.Time          `json:"timestamp"`
}

type ServiceStatus struct {
	Name      string `json:"name"`
	Port      int    `json:"port"`
	Healthy   bool   `json:"healthy"`
	Latency   int64  `json:"latency_ms"`
}

var services = []struct {
	Name string
	Port int
}{
	{"control-plane",       8000},
	{"fee-engine",          8300},
	{"search",              8306},
	{"currency",            8311},
	{"mpesa",               8312},
	{"subscriptions",       8313},
	{"scheduled-jobs",      8314},
	{"markets",             8315},
	{"bank-import",         8317},
	{"erp-engine",          8318},
	{"docgen",              8319},
	{"business-engine",     8320},
	{"validation-service",  8321},
}

func collectMetrics() NodeMetrics {
	cpuPcts, _ := cpu.Percent(time.Second, false)
	cpuPct := 0.0
	if len(cpuPcts) > 0 {
		cpuPct = cpuPcts[0]
	}

	memInfo, _ := mem.VirtualMemory()
	diskInfo, _ := disk.Usage("/")

	var svcStatuses []ServiceStatus
	var wg sync.WaitGroup
	mu := &sync.Mutex{}

	for _, svc := range services {
		wg.Add(1)
		go func(name string, port int) {
			defer wg.Done()
			start   := time.Now()
			url     := fmt.Sprintf("http://localhost:%d/health", port)
			client  := &http.Client{Timeout: 3 * time.Second}
			resp, err := client.Get(url)
			latency := time.Since(start).Milliseconds()
			healthy := err == nil && resp != nil && resp.StatusCode == 200
			if resp != nil {
				resp.Body.Close()
			}
			mu.Lock()
			svcStatuses = append(svcStatuses, ServiceStatus{
				Name:    name,
				Port:    port,
				Healthy: healthy,
				Latency: latency,
			})
			mu.Unlock()
		}(svc.Name, svc.Port)
	}
	wg.Wait()

	return NodeMetrics{
		NodeID:     nodeID,
		Role:       nodeRole,
		OS:         runtime.GOOS,
		Arch:       runtime.GOARCH,
		CPUPercent: cpuPct,
		MemTotal:   memInfo.Total,
		MemUsed:    memInfo.Used,
		MemPercent: memInfo.UsedPercent,
		DiskTotal:  diskInfo.Total,
		DiskUsed:   diskInfo.Used,
		DiskPercent:diskInfo.UsedPercent,
		Services:   svcStatuses,
		Timestamp:  time.Now().UTC(),
	}
}

// ── HEARTBEAT ─────────────────────────────────────────────────

func sendHeartbeat(metrics NodeMetrics) error {
	payload, err := json.Marshal(metrics)
	if err != nil {
		return err
	}

	req, err := http.NewRequest(
		http.MethodPost,
		controlPlaneURL+"/internal/agent/heartbeat",
		bytes.NewBuffer(payload),
	)
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Agent-Token", agentToken)
	req.Header.Set("X-Node-ID", nodeID)

	client := &http.Client{Timeout: 10 * time.Second}
	resp, err := client.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return fmt.Errorf("heartbeat rejected: %d", resp.StatusCode)
	}
	return nil
}

// ── COMMAND EXECUTION ─────────────────────────────────────────

type AgentCommand struct {
	CommandID string            `json:"command_id"`
	Action    string            `json:"action"`
	Params    map[string]string `json:"params"`
}

type CommandResult struct {
	CommandID string `json:"command_id"`
	NodeID    string `json:"node_id"`
	Success   bool   `json:"success"`
	Output    string `json:"output"`
	Error     string `json:"error,omitempty"`
}

func executeCommand(cmd AgentCommand) CommandResult {
	result := CommandResult{
		CommandID: cmd.CommandID,
		NodeID:    nodeID,
	}

	switch cmd.Action {

	case "restart_service":
		svc := cmd.Params["service"]
		if svc == "" {
			result.Error = "service param required"
			return result
		}
		out, err := exec.Command("docker", "compose", "restart", svc).
			CombinedOutput()
		result.Output = string(out)
		result.Success = err == nil
		if err != nil {
			result.Error = err.Error()
		}

	case "health_check":
		metrics := collectMetrics()
		payload, _ := json.Marshal(metrics)
		result.Output  = string(payload)
		result.Success = true

	case "get_logs":
		svc   := cmd.Params["service"]
		lines := cmd.Params["lines"]
		if lines == "" { lines = "100" }
		out, err := exec.Command(
			"docker", "compose", "logs", "--tail="+lines, svc,
		).CombinedOutput()
		result.Output  = string(out)
		result.Success = err == nil
		if err != nil {
			result.Error = err.Error()
		}

	case "scale_service":
		svc     := cmd.Params["service"]
		replicas:= cmd.Params["replicas"]
		out, err := exec.Command(
			"docker", "compose", "up", "-d", "--scale",
			svc+"="+replicas, svc,
		).CombinedOutput()
		result.Output  = string(out)
		result.Success = err == nil
		if err != nil {
			result.Error = err.Error()
		}

	case "rotate_key":
		keyType := cmd.Params["key_type"]
		// In production: call secrets manager rotation API
		// Here: signal the service to reload its key
		out, err := exec.Command(
			"docker", "compose", "exec", "-T",
			"control-plane", "curl", "-sf",
			"http://localhost:8000/internal/rotate-key?type="+keyType,
		).CombinedOutput()
		result.Output  = string(out)
		result.Success = err == nil
		if err != nil {
			result.Error = err.Error()
		}

	case "disk_usage":
		out, _ := exec.Command("df", "-h").CombinedOutput()
		result.Output  = string(out)
		result.Success = true

	case "run_backup":
		out, err := exec.Command(
			"bash", "/opt/senti/scripts/backup.sh",
		).CombinedOutput()
		result.Output  = string(out)
		result.Success = err == nil
		if err != nil {
			result.Error = err.Error()
		}

	default:
		result.Error = "unknown action: " + cmd.Action
	}

	return result
}

// ── POLL FOR COMMANDS ─────────────────────────────────────────

func pollCommands() {
	req, err := http.NewRequest(
		http.MethodGet,
		controlPlaneURL+"/internal/agent/commands?node_id="+nodeID,
		nil,
	)
	if err != nil {
		return
	}
	req.Header.Set("X-Agent-Token", agentToken)

	client := &http.Client{Timeout: 10 * time.Second}
	resp, err := client.Do(req)
	if err != nil || resp.StatusCode != http.StatusOK {
		return
	}
	defer resp.Body.Close()

	var commands []AgentCommand
	if err := json.NewDecoder(resp.Body).Decode(&commands); err != nil {
		return
	}

	for _, cmd := range commands {
		log.Printf("Executing command: %s (%s)", cmd.Action, cmd.CommandID)
		result := executeCommand(cmd)
		reportResult(result)
	}
}

func reportResult(result CommandResult) {
	payload, _ := json.Marshal(result)
	req, _ := http.NewRequest(
		http.MethodPost,
		controlPlaneURL+"/internal/agent/command-result",
		bytes.NewBuffer(payload),
	)
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Agent-Token", agentToken)

	client := &http.Client{Timeout: 10 * time.Second}
	resp, err := client.Do(req)
	if err != nil {
		log.Printf("Failed to report result: %v", err)
		return
	}
	resp.Body.Close()
}

// ── LOCAL HTTP SERVER (for Prometheus scraping) ───────────────

func metricsHandler(w http.ResponseWriter, r *http.Request) {
	metrics := collectMetrics()
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(metrics)
}

func healthHandler(w http.ResponseWriter, r *http.Request) {
	w.WriteHeader(http.StatusOK)
	fmt.Fprint(w, `{"status":"ok","agent":"senti-node-agent"}`)
}

// ── MAIN ──────────────────────────────────────────────────────

func main() {
	log.Printf("Senti Node Agent starting: node=%s role=%s", nodeID, nodeRole)

	// Register with control plane
	registration := map[string]string{
		"node_id":  nodeID,
		"role":     nodeRole,
		"os":       runtime.GOOS,
		"arch":     runtime.GOARCH,
	}
	regPayload, _ := json.Marshal(registration)

	for i := 0; i < 5; i++ {
		req, _ := http.NewRequest(
			http.MethodPost,
			controlPlaneURL+"/internal/agent/register",
			bytes.NewBuffer(regPayload),
		)
		req.Header.Set("Content-Type", "application/json")
		req.Header.Set("X-Agent-Token", agentToken)

		client := &http.Client{Timeout: 10 * time.Second}
		resp, err := client.Do(req)
		if err == nil && resp.StatusCode == http.StatusOK {
			log.Println("Registered with control plane")
			resp.Body.Close()
			break
		}
		log.Printf("Registration attempt %d failed, retrying...", i+1)
		time.Sleep(5 * time.Second)
	}

	// Start local HTTP server
	mux := http.NewServeMux()
	mux.HandleFunc("/metrics", metricsHandler)
	mux.HandleFunc("/health",  healthHandler)

	go func() {
		log.Printf("Agent listening on :%s", agentPort)
		if err := http.ListenAndServe(":"+agentPort, mux); err != nil {
			log.Fatalf("Agent HTTP server failed: %v", err)
		}
	}()

	// Main loop
	ticker   := time.NewTicker(time.Duration(heartbeatSecs) * time.Second)
	cmdPoll  := time.NewTicker(10 * time.Second)
	defer ticker.Stop()
	defer cmdPoll.Stop()

	for {
		select {
		case <-ticker.C:
			metrics := collectMetrics()
			if err := sendHeartbeat(metrics); err != nil {
				log.Printf("Heartbeat failed: %v", err)
			}

		case <-cmdPoll.C:
			pollCommands()
		}
	}
}
