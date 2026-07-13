# digital_workers/objectives/objectives_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: a persona's
# "objective" is a real Planning Engine goal - digital_workers.rs's
# real goal_templates dispatch straight into planning.rs's real
# create_goal, confirmed directly (digital_workers.rs imports
# planning::{create_goal, CreateGoalPayload, GoalStepInput} by name).
# Not a separate objectives system.

REAL_BACKEND = "core/api/src/planning.rs::create_goal (imported directly by digital_workers.rs)"

if __name__ == "__main__":
    print(f"[digital_workers/objectives] real backend: {REAL_BACKEND}")
