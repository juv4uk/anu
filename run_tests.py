#!/usr/bin/env python3
"""Run Anu's full test suite."""

import os
import sys

TOOLS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "tools")
sys.path.insert(0, TOOLS)

from test_runner import main

if __name__ == "__main__":
    main()
