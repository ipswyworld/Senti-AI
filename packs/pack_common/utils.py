import re
from typing import Tuple, Optional

# A regex for standard semver: major.minor.patch[-prerelease][+build]
SEMVER_REGEX = re.compile(
    r'^v?(?P<major>0|[1-9]\d*)\.'
    r'(?P<minor>0|[1-9]\d*)\.'
    r'(?P<patch>0|[1-9]\d*)'
    r'(?:-(?P<prerelease>(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?'
    r'(?:\+(?P<buildmetadata>[0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$'
)

def parse_semver(version_str: str) -> Tuple[int, int, int, Optional[str]]:
    """
    Parses a semver version string.
    Returns (major, minor, patch, prerelease).
    Raises ValueError if version_str is not valid semver.
    """
    match = SEMVER_REGEX.match(version_str.strip())
    if not match:
        # Fallback to loose matching if strict semver fails
        loose_match = re.match(r'^v?(\d+)(?:\.(\d+))?(?:\.(\d+))?(.*)$', version_str.strip())
        if not loose_match:
            raise ValueError(f"Invalid version format: '{version_str}'")
        groups = loose_match.groups()
        major = int(groups[0])
        minor = int(groups[1]) if groups[1] is not None else 0
        patch = int(groups[2]) if groups[2] is not None else 0
        prerelease = groups[3].lstrip('-') if groups[3] else None
        return (major, minor, patch, prerelease or None)
        
    gd = match.groupdict()
    return (
        int(gd['major']),
        int(gd['minor']),
        int(gd['patch']),
        gd['prerelease']
    )

def compare_versions(v1: str, v2: str) -> int:
    """
    Compares two semver version strings.
    Returns:
       -1 if v1 < v2
        0 if v1 == v2
        1 if v1 > v2
    """
    try:
        maj1, min1, pat1, pre1 = parse_semver(v1)
        maj2, min2, pat2, pre2 = parse_semver(v2)
    except ValueError:
        # fallback to string comparison
        if v1 == v2:
            return 0
        return -1 if v1 < v2 else 1

    # Compare major, minor, patch
    if maj1 != maj2:
        return -1 if maj1 < maj2 else 1
    if min1 != min2:
        return -1 if min1 < min2 else 1
    if pat1 != pat2:
        return -1 if pat1 < pat2 else 1

    # Compare prereleases (none is newer/higher than some)
    if pre1 is None and pre2 is None:
        return 0
    if pre1 is None:
        return 1  # v1 (no prerelease) > v2 (has prerelease)
    if pre2 is None:
        return -1 # v1 (has prerelease) < v2 (no prerelease)

    # Simple alphanumeric comparison of prerelease strings
    if pre1 == pre2:
        return 0
    return -1 if pre1 < pre2 else 1

def match_version(version: str, constraint: str) -> bool:
    """
    Checks if version satisfies a constraint.
    Supported constraints:
      - "1.2.3" or "==1.2.3": exact match
      - ">=1.2.3": greater than or equal to
      - "<=1.2.3": less than or equal to
      - ">1.2.3": greater than
      - "<1.2.3": less than
      - "^1.2.3": compatible (same major, minor >= 2, patch >= 3)
      - "~1.2.3": reasonably close (same major and minor, patch >= 3)
      - "*": matches any version
    """
    constraint = constraint.strip()
    if not constraint or constraint == "*":
        return True

    # Parse operator
    operators = [">=", "<=", "==", "^", "~", ">", "<", "="]
    op = ""
    ver_part = constraint
    for o in operators:
        if constraint.startswith(o):
            op = o
            ver_part = constraint[len(o):].strip()
            break

    if op == "" or op == "=":
        op = "=="

    # Perform comparison
    cmp = compare_versions(version, ver_part)

    if op == "==":
        return cmp == 0
    elif op == ">=":
        return cmp >= 0
    elif op == "<=":
        return cmp <= 0
    elif op == ">":
        return cmp > 0
    elif op == "<":
        return cmp < 0
    elif op == "^":
        # Compatible with
        try:
            maj_v, min_v, pat_v, _ = parse_semver(version)
            maj_c, min_c, pat_c, _ = parse_semver(ver_part)
        except ValueError:
            return False

        if cmp < 0:
            return False

        if maj_c > 0:
            return maj_v == maj_c
        elif min_c > 0:
            return maj_v == 0 and min_v == min_c
        else:
            return maj_v == 0 and min_v == 0 and pat_v == pat_c
    elif op == "~":
        # Tilde compatibility
        try:
            maj_v, min_v, pat_v, _ = parse_semver(version)
            maj_c, min_c, pat_c, _ = parse_semver(ver_part)
        except ValueError:
            return False

        if cmp < 0:
            return False
        return maj_v == maj_c and min_v == min_c

    return False
