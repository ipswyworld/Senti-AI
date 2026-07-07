# Environment Configuration Compiler Script for Senti AI V2

import os
import sys
import subprocess

# Ensure jinja2 is installed
try:
    import jinja2
except ImportError:
    print("Installing jinja2 package...")
    subprocess.check_call([sys.executable, "-m", "pip", "install", "jinja2"])
    import jinja2

# Define environment variables
ENV_CONFIGS = {
    "local": {
        "server_name": "localhost",
        "base_domain": "localhost",
        "control_plane_addr": "127.0.0.1:8000",
        "fee_engine_addr": "127.0.0.1:8300",
        "mpesa_service_addr": "127.0.0.1:8312",
        "erp_engine_addr": "127.0.0.1:8318",
        "business_engine_addr": "127.0.0.1:8320",
        "markets_service_addr": "127.0.0.1:8315",
        "docgen_service_addr": "127.0.0.1:8319",
        "bank_import_addr": "127.0.0.1:8317",
        "currency_service_addr": "127.0.0.1:8311",
        "search_service_addr": "127.0.0.1:8306",
        "subscriptions_addr": "127.0.0.1:8313",
        "scheduled_jobs_addr": "127.0.0.1:8314",
        "validation_service_addr": "127.0.0.1:8321",
        "modsecurity_status": "off",
        "modsecurity_rules_file": "/etc/nginx/modsecurity/main.conf",
        "nginx_conf_dir": "/etc/nginx/conf.d",
        "nginx_errors_dir": "/etc/nginx/errors",
        "nginx_root_dir": "/etc/nginx",
        "namespace": "senti-local",
        "environment": "local",
        "control_plane_replicas": 1,
        "fee_engine_replicas": 1,
        "mpesa_service_replicas": 1,
        "image_registry": "senti-local",
        "image_tag": "dev",
        "control_plane_cpu_limit": '"1"',
        "control_plane_memory_limit": "512Mi",
        "control_plane_cpu_request": "100m",
        "control_plane_memory_request": "128Mi",
        "kafka_brokers": "kafka:9093",
        "fee_engine_url": "http://fee_engine:8300",
        "senti_api_url": "http://control_plane:8000",
        "qdrant_url": "http://qdrant:6333",
        "mtls_ca_path": "/etc/senti/pki/ca/ca.crt",
        "log_level": "debug"
    },
    "staging": {
        "server_name": "staging-api.senti.ai",
        "base_domain": "staging.senti.ai",
        "control_plane_addr": "control-plane-svc.senti.svc.cluster.local:8000",
        "fee_engine_addr": "fee-engine-svc.senti.svc.cluster.local:8300",
        "mpesa_service_addr": "mpesa-service-svc.senti.svc.cluster.local:8312",
        "erp_engine_addr": "erp-engine-svc.senti.svc.cluster.local:8318",
        "business_engine_addr": "business-engine-svc.senti.svc.cluster.local:8320",
        "markets_service_addr": "markets-service-svc.senti.svc.cluster.local:8315",
        "docgen_service_addr": "docgen-service-svc.senti.svc.cluster.local:8319",
        "bank_import_addr": "bank-import-svc.senti.svc.cluster.local:8317",
        "currency_service_addr": "currency-service-svc.senti.svc.cluster.local:8311",
        "search_service_addr": "search-service-svc.senti.svc.cluster.local:8306",
        "subscriptions_addr": "subscriptions-svc.senti.svc.cluster.local:8313",
        "scheduled_jobs_addr": "scheduled-jobs-svc.senti.svc.cluster.local:8314",
        "validation_service_addr": "validation-service-svc.senti.svc.cluster.local:8321",
        "modsecurity_status": "DetectionOnly",
        "modsecurity_rules_file": "/etc/nginx/modsecurity/main.conf",
        "nginx_conf_dir": "/etc/nginx/conf.d",
        "nginx_errors_dir": "/etc/nginx/errors",
        "nginx_root_dir": "/etc/nginx",
        "namespace": "senti-staging",
        "environment": "staging",
        "control_plane_replicas": 2,
        "fee_engine_replicas": 2,
        "mpesa_service_replicas": 2,
        "image_registry": "gcr.io/senti-staging",
        "image_tag": "staging-latest",
        "control_plane_cpu_limit": '"2"',
        "control_plane_memory_limit": "1Gi",
        "control_plane_cpu_request": "250m",
        "control_plane_memory_request": "256Mi",
        "kafka_brokers": "kafka-service:9093",
        "fee_engine_url": "http://fee-engine-svc:8300",
        "senti_api_url": "http://control-plane-svc:8000",
        "qdrant_url": "http://qdrant-svc:6333",
        "mtls_ca_path": "/etc/senti/pki/ca/ca.crt",
        "log_level": "info"
    },
    "prod": {
        "server_name": "api.senti.ai",
        "base_domain": "senti.ai",
        "control_plane_addr": "control-plane-svc.senti.svc.cluster.local:8000",
        "fee_engine_addr": "fee-engine-svc.senti.svc.cluster.local:8300",
        "mpesa_service_addr": "mpesa-service-svc.senti.svc.cluster.local:8312",
        "erp_engine_addr": "erp-engine-svc.senti.svc.cluster.local:8318",
        "business_engine_addr": "business-engine-svc.senti.svc.cluster.local:8320",
        "markets_service_addr": "markets-service-svc.senti.svc.cluster.local:8315",
        "docgen_service_addr": "docgen-service-svc.senti.svc.cluster.local:8319",
        "bank_import_addr": "bank-import-svc.senti.svc.cluster.local:8317",
        "currency_service_addr": "currency-service-svc.senti.svc.cluster.local:8311",
        "search_service_addr": "search-service-svc.senti.svc.cluster.local:8306",
        "subscriptions_addr": "subscriptions-svc.senti.svc.cluster.local:8313",
        "scheduled_jobs_addr": "scheduled-jobs-svc.senti.svc.cluster.local:8314",
        "validation_service_addr": "validation-service-svc.senti.svc.cluster.local:8321",
        "modsecurity_status": "on",
        "modsecurity_rules_file": "/etc/nginx/modsecurity/main.conf",
        "nginx_conf_dir": "/etc/nginx/conf.d",
        "nginx_errors_dir": "/etc/nginx/errors",
        "nginx_root_dir": "/etc/nginx",
        "namespace": "senti",
        "environment": "production",
        "control_plane_replicas": 3,
        "fee_engine_replicas": 3,
        "mpesa_service_replicas": 3,
        "image_registry": "gcr.io/senti-prod",
        "image_tag": "latest",
        "control_plane_cpu_limit": '"2"',
        "control_plane_memory_limit": "2Gi",
        "control_plane_cpu_request": "250m",
        "control_plane_memory_request": "256Mi",
        "kafka_brokers": "kafka-service:9093",
        "fee_engine_url": "http://fee-engine-svc:8300",
        "senti_api_url": "http://control-plane-svc:8000",
        "qdrant_url": "http://qdrant-svc:6333",
        "mtls_ca_path": "/etc/senti/pki/ca/ca.crt",
        "log_level": "info"
    }
}

def render_template(tpl_path, dest_path, context):
    with open(tpl_path, 'r', encoding='utf-8') as f:
        template_content = f.read()
    
    template = jinja2.Template(template_content)
    rendered = template.render(context)
    
    dest_dir = os.path.dirname(dest_path)
    if not os.path.exists(dest_dir):
        os.makedirs(dest_dir)
        
    with open(dest_path, 'w', encoding='utf-8') as f:
        f.write(rendered)
    print(f"Rendered: {tpl_path} -> {dest_path}")

def main():
    if len(sys.argv) < 2:
        print("Usage: python generate_configs.py <local|staging|prod>")
        sys.exit(1)
        
    env = sys.argv[1]
    if env not in ENV_CONFIGS:
        print(f"Invalid environment. Choose from: {list(ENV_CONFIGS.keys())}")
        sys.exit(1)
        
    context = ENV_CONFIGS[env]
    base_dir = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    tpl_dir = os.path.join(base_dir, "templates")
    out_dir = os.path.join(base_dir, "build", env)
    
    print(f"Generating configurations for environment: {env}")
    
    # Render Nginx templates
    nginx_tpls = [
        ("nginx/conf.d/api.conf.j2", "nginx/conf.d/api.conf"),
        ("nginx/conf.d/upstreams.conf.j2", "nginx/conf.d/upstreams.conf"),
        ("nginx/conf.d/modsecurity.conf.j2", "nginx/conf.d/modsecurity.conf")
    ]
    
    for tpl_rel, dest_rel in nginx_tpls:
        tpl_path = os.path.join(tpl_dir, tpl_rel)
        dest_path = os.path.join(out_dir, dest_rel)
        if os.path.exists(tpl_path):
            render_template(tpl_path, dest_path, context)
            
    # Render Kubernetes templates
    k8s_tpls = [
        ("k8s/configmap.yaml.j2", "k8s/configmap.yaml"),
        ("k8s/deployments/control-plane.yaml.j2", "k8s/deployments/control-plane.yaml"),
        ("k8s/deployments/fee-engine.yaml.j2", "k8s/deployments/fee-engine.yaml"),
        ("k8s/deployments/mpesa-service.yaml.j2", "k8s/deployments/mpesa-service.yaml")
    ]
    
    for tpl_rel, dest_rel in k8s_tpls:
        tpl_path = os.path.join(tpl_dir, tpl_rel)
        dest_path = os.path.join(out_dir, dest_rel)
        if os.path.exists(tpl_path):
            render_template(tpl_path, dest_path, context)
            
    print(f"Successfully generated all configurations under build/{env}/")

if __name__ == "__main__":
    main()
