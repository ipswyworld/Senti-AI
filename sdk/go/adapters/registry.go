// infra/adapters/registry.go
// Provider registry — manages all cloud adapters

package adapters

import (
	"context"
	"fmt"
	"sync"
)

type Registry struct {
	mu       sync.RWMutex
	adapters map[string]CloudProvider
}

func NewRegistry() *Registry {
	return &Registry{adapters: make(map[string]CloudProvider)}
}

func (r *Registry) Register(providerID string, adapter CloudProvider) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.adapters[providerID] = adapter
}

func (r *Registry) Get(providerID string) (CloudProvider, error) {
	r.mu.RLock()
	defer r.mu.RUnlock()
	if a, ok := r.adapters[providerID]; ok {
		return a, nil
	}
	return nil, fmt.Errorf("provider not registered: %s", providerID)
}

func (r *Registry) AllNodes(ctx context.Context) ([]Node, error) {
	r.mu.RLock()
	adapters := make(map[string]CloudProvider, len(r.adapters))
	for k, v := range r.adapters {
		adapters[k] = v
	}
	r.mu.RUnlock()

	var allNodes []Node
	var mu sync.Mutex
	var wg sync.WaitGroup

	for provID, adapter := range adapters {
		wg.Add(1)
		go func(pid string, a CloudProvider) {
			defer wg.Done()
			nodes, err := a.ListNodes(ctx)
			if err != nil {
				return
			}
			mu.Lock()
			allNodes = append(allNodes, nodes...)
			mu.Unlock()
		}(provID, adapter)
	}
	wg.Wait()
	return allNodes, nil
}

func (r *Registry) AllCosts(ctx context.Context) ([]ProviderCost, error) {
	r.mu.RLock()
	adapters := make(map[string]CloudProvider, len(r.adapters))
	for k, v := range r.adapters {
		adapters[k] = v
	}
	r.mu.RUnlock()

	var costs []ProviderCost
	var mu sync.Mutex
	var wg sync.WaitGroup

	for _, adapter := range adapters {
		wg.Add(1)
		go func(a CloudProvider) {
			defer wg.Done()
			cost, err := a.GetCost(ctx)
			if err != nil {
				return
			}
			mu.Lock()
			costs = append(costs, cost)
			mu.Unlock()
		}(adapter)
	}
	wg.Wait()
	return costs, nil
}
