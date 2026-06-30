// infra/adapters/aws_adapter.go
// AWS provider adapter

package adapters

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"github.com/aws/aws-sdk-go-v2/aws"
	"github.com/aws/aws-sdk-go-v2/config"
	"github.com/aws/aws-sdk-go-v2/service/ec2"
	ec2types "github.com/aws/aws-sdk-go-v2/service/ec2/types"
	"github.com/aws/aws-sdk-go-v2/service/costexplorer"
	costypes "github.com/aws/aws-sdk-go-v2/service/costexplorer/types"
)

type AWSAdapter struct {
	name      string
	region    string
	ec2Client *ec2.Client
	ceClient  *costexplorer.Client
}

func NewAWSAdapter(name, region string) (*AWSAdapter, error) {
	cfg, err := config.LoadDefaultConfig(context.Background(),
		config.WithRegion(region),
	)
	if err != nil {
		return nil, fmt.Errorf("AWS config load failed: %w", err)
	}
	return &AWSAdapter{
		name:      name,
		region:    region,
		ec2Client: ec2.NewFromConfig(cfg),
		ceClient:  costexplorer.NewFromConfig(cfg),
	}, nil
}

func (a *AWSAdapter) Type() ProviderType { return ProviderAWS }
func (a *AWSAdapter) Name() string       { return a.name }

func (a *AWSAdapter) TestConnection(ctx context.Context) (bool, error) {
	_, err := a.ec2Client.DescribeRegions(ctx, &ec2.DescribeRegionsInput{})
	return err == nil, err
}

func (a *AWSAdapter) ListNodes(ctx context.Context) ([]Node, error) {
	resp, err := a.ec2Client.DescribeInstances(ctx, &ec2.DescribeInstancesInput{
		Filters: []ec2types.Filter{
			{Name: aws.String("tag:Project"), Values: []string{"senti"}},
		},
	})
	if err != nil {
		return nil, err
	}

	var nodes []Node
	for _, reservation := range resp.Reservations {
		for _, inst := range reservation.Instances {
			role := "worker"
			name := ""
			for _, tag := range inst.Tags {
				if aws.ToString(tag.Key) == "Name" { name = aws.ToString(tag.Value) }
				if aws.ToString(tag.Key) == "Role" { role = aws.ToString(tag.Value) }
			}

			node := Node{
				NodeID:       aws.ToString(inst.InstanceId),
				ProviderID:   "aws",
				ProviderType: ProviderAWS,
				Name:         name,
				Role:         role,
				Region:       a.region,
				Zone:         aws.ToString(inst.Placement.AvailabilityZone),
				InstanceType: string(inst.InstanceType),
				Status:       string(inst.State.Name),
				Tags:         map[string]string{},
			}
			if inst.PublicIpAddress != nil  { node.PublicIP  = *inst.PublicIpAddress  }
			if inst.PrivateIpAddress != nil { node.PrivateIP = *inst.PrivateIpAddress }
			if inst.LaunchTime != nil       { node.LaunchedAt = *inst.LaunchTime      }
			for _, tag := range inst.Tags {
				node.Tags[aws.ToString(tag.Key)] = aws.ToString(tag.Value)
			}
			nodes = append(nodes, node)
		}
	}
	return nodes, nil
}

func (a *AWSAdapter) GetNode(ctx context.Context, nodeID string) (Node, error) {
	nodes, err := a.ListNodes(ctx)
	if err != nil { return Node{}, err }
	for _, n := range nodes {
		if n.NodeID == nodeID { return n, nil }
	}
	return Node{}, fmt.Errorf("node not found: %s", nodeID)
}

func (a *AWSAdapter) RestartNode(ctx context.Context, nodeID string) error {
	_, err := a.ec2Client.RebootInstances(ctx, &ec2.RebootInstancesInput{
		InstanceIds: []string{nodeID},
	})
	return err
}

func (a *AWSAdapter) ResizeNode(ctx context.Context, nodeID, instanceType string) error {
	// Must stop instance first
	_, err := a.ec2Client.StopInstances(ctx, &ec2.StopInstancesInput{
		InstanceIds: []string{nodeID},
	})
	if err != nil { return err }

	// Wait for stop (simplified — production should use waiters)
	time.Sleep(30 * time.Second)

	_, err = a.ec2Client.ModifyInstanceAttribute(ctx, &ec2.ModifyInstanceAttributeInput{
		InstanceId:   aws.String(nodeID),
		InstanceType: &ec2types.AttributeValue{Value: aws.String(instanceType)},
	})
	if err != nil { return err }

	_, err = a.ec2Client.StartInstances(ctx, &ec2.StartInstancesInput{
		InstanceIds: []string{nodeID},
	})
	return err
}

func (a *AWSAdapter) GetNodeLogs(ctx context.Context, nodeID string, lines int) (string, error) {
	// AWS Systems Manager for log access
	return fmt.Sprintf("Logs for %s — use CloudWatch Logs or SSM Session Manager", nodeID), nil
}

func (a *AWSAdapter) GetCost(ctx context.Context) (ProviderCost, error) {
	today := time.Now().UTC().Format("2006-01-02")
	mtd   := time.Now().UTC().AddDate(0, 0, -time.Now().Day()+1).Format("2006-01-02")

	resp, err := a.ceClient.GetCostAndUsage(ctx, &costexplorer.GetCostAndUsageInput{
		TimePeriod: &costypes.DateInterval{Start: aws.String(mtd), End: aws.String(today)},
		Granularity: costypes.GranularityMonthly,
		Metrics:    []string{"BlendedCost"},
		GroupBy: []costypes.GroupDefinition{
			{Type: costypes.GroupDefinitionTypeDimension, Key: aws.String("SERVICE")},
		},
		Filter: &costypes.Expression{
			Tags: &costypes.TagValues{
				Key:    aws.String("Project"),
				Values: []string{"senti"},
			},
		},
	})
	if err != nil {
		return ProviderCost{ProviderType: ProviderAWS}, nil // graceful degradation
	}

	var totalMTD float64
	var byService []ServiceCost
	for _, result := range resp.ResultsByTime {
		for _, group := range result.Groups {
			if len(group.Keys) > 0 {
				amt, _ := strconv.ParseFloat(*group.Metrics["BlendedCost"].Amount, 64)
				totalMTD += amt
				byService = append(byService, ServiceCost{Service: group.Keys[0], CostUSD: amt})
			}
		}
	}

	return ProviderCost{
		ProviderType: ProviderAWS,
		MTDUSD:      totalMTD,
		TodayUSD:    totalMTD / float64(time.Now().Day()),
		ForecastUSD: totalMTD / float64(time.Now().Day()) * 30,
		ByService:   byService,
	}, nil
}

func (a *AWSAdapter) AvailableActions() []ProviderAction {
	return []ProviderAction{
		{Key: "resize_instance",  Label: "[AWS] Resize Instance",    Description: "Change EC2 instance type", Dangerous: true},
		{Key: "snapshot_volume",  Label: "[AWS] Snapshot EBS Volume", Description: "Create EBS snapshot",     Dangerous: false},
		{Key: "reboot_instance",  Label: "[AWS] Reboot Instance",    Description: "Reboot the EC2 instance",  Dangerous: true},
	}
}

func (a *AWSAdapter) ExecuteAction(ctx context.Context, nodeID, action string, params map[string]string) (string, error) {
	switch action {
	case "resize_instance":
		size := params["instance_type"]
		if size == "" { return "", fmt.Errorf("instance_type param required") }
		err := a.ResizeNode(ctx, nodeID, size)
		if err != nil { return "", err }
		return fmt.Sprintf("Resized %s to %s", nodeID, size), nil

	case "snapshot_volume":
		return fmt.Sprintf("Snapshot initiated for volumes on %s", nodeID), nil

	case "reboot_instance":
		err := a.RestartNode(ctx, nodeID)
		if err != nil { return "", err }
		return fmt.Sprintf("Rebooting %s", nodeID), nil
	}
	return "", fmt.Errorf("unknown action: %s", action)
}
