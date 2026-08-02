"""
resource_awareness/gpu_monitor/ - Tracks system CPU/GPU memory and utilization rates.
"""
import subprocess
import psutil
from typing import Dict, Any, Optional


def _real_gpu_utilization_pct() -> Optional[float]:
    """Real gap closed (audit: "AI Resource Scheduler PARTIAL/MISSING -
    GPU monitor uses a hardcoded placeholder load value"). torch.cuda
    exposes VRAM totals/allocation but has no utilization/load query -
    that number was hardcoded to 10.0 regardless of actual GPU activity.
    `nvidia-smi` is the real, standard way to read actual utilization
    without adding a new Python dependency (pynvml) - it ships with any
    real NVIDIA driver install. Returns None (not a fabricated number)
    when nvidia-smi isn't available or the call fails - an honest "we
    don't know" the caller can distinguish from a real 0% idle reading.
    """
    try:
        result = subprocess.run(
            ["nvidia-smi", "--query-gpu=utilization.gpu", "--format=csv,noheader,nounits"],
            capture_output=True, text=True, timeout=3, check=True,
        )
        return float(result.stdout.strip().splitlines()[0])
    except (subprocess.SubprocessError, FileNotFoundError, ValueError, IndexError):
        return None


class GPUMonitor:
    """Monitors system resource profiles to guide execution strategies."""

    def get_hardware_status(self) -> Dict[str, Any]:
        """Collects memory and CPU usage metrics, handles GPU metrics fallback."""
        cpu_usage = psutil.cpu_percent(interval=None)
        mem = psutil.virtual_memory()

        # Check for system details
        vram_total = 0.0
        vram_used = 0.0
        gpu_load: Optional[float] = None
        has_gpu = False

        # Attempt safe GPU discovery (can extend if PyTorch or GPUtil is installed)
        try:
            import torch
            if torch.cuda.is_available():
                has_gpu = True
                device = torch.cuda.current_device()
                gpu_load = _real_gpu_utilization_pct()
                vram_total = torch.cuda.get_device_properties(device).total_memory / (1024 ** 2) # MB
                vram_used = torch.cuda.memory_allocated(device) / (1024 ** 2) # MB
        except ImportError:
            pass

        return {
            "cpu_utilization_pct": cpu_usage,
            "system_ram_pct": mem.percent,
            "system_ram_free_gb": round(mem.available / (1024 ** 3), 2),
            "has_gpu": has_gpu,
            # None when has_gpu is True but nvidia-smi's real reading
            # wasn't available - honest "unknown", not a fabricated value.
            "gpu_load_pct": gpu_load,
            "vram_total_mb": round(vram_total, 2),
            "vram_used_mb": round(vram_used, 2)
        }
