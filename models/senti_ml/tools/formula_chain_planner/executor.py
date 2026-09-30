"""
Executes a Plan produced by planner.plan(): calls the real formula functions
in dependency order, threading each formula's output into the next one's
input by concept name. This is the boundary where the planner's proposal
becomes an actual (verified, where available) computed result — the planner
never invents numbers itself, it only decides which formulas to call.
"""

from typing import Dict

from .planner import Plan
from .types import FormulaMeta


class PlanExecutionError(RuntimeError):
    pass


def execute(plan: Plan, metas: Dict[str, FormulaMeta], known_values: Dict[str, float]) -> Dict[str, float]:
    if plan.unresolved:
        raise PlanExecutionError(f"No plan exists for goal '{plan.goal}' from the given inputs.")

    values: Dict[str, float] = dict(known_values)

    for step in plan.steps:
        meta = metas[step.formula]
        kwargs = {}
        for param_name, concept in meta.inputs.items():
            if concept not in values:
                raise PlanExecutionError(
                    f"Step '{step.formula}' needs concept '{concept}' but it was never computed."
                )
            kwargs[param_name] = values[concept]

        result = meta.fn(**kwargs)

        if step.output_key == "_":
            values[step.head] = result
        else:
            values[step.head] = result[step.output_key]

    return values
