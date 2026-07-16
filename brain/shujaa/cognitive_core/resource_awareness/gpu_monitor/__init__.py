"""
resource_awareness/gpu_monitor/ - Tracks system CPU/GPU memory and utilization rates.
"""
import psutil
from typing import Dict, Any


class GPUMonitor:
    """Monitors system resource profiles to guide execution strategies."""

    def get_hardware_status(self) -> Dict[str, Any]:
        """Collects memory and CPU usage metrics, handles GPU metrics fallback."""
        cpu_usage = psutil.cpu_percent(interval=None)
        mem = psutil.virtual_memory()

        # Check for system details
        vram_total = 0.0
        vram_used = 0.0
        gpu_load = 0.0
        has_gpu = False

        # Attempt safe GPU discovery (can extend if PyTorch or GPUtil is installed)
        try:
            import torch
            if torch.cuda.is_available():
                has_gpu = True
                device = torch.cuda.current_device()
                gpu_load = 10.0  # Placeholder load
                vram_total = torch.cuda.get_device_properties(device).total_memory / (1024 ** 2) # MB
                vram_used = torch.cuda.memory_allocated(device) / (1024 ** 2) # MB
        except ImportError:
            pass

        return {
            "cpu_utilization_pct": cpu_usage,
            "system_ram_pct": mem.percent,
            "system_ram_free_gb": round(mem.available / (1024 ** 3), 2),
            "has_gpu": has_gpu,
            "gpu_load_pct": gpu_load,
            "vram_total_mb": round(vram_total, 2),
            "vram_used_mb": round(vram_used, 2)
        }
