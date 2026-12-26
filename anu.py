#!/usr/bin/env python3
"""Anu command-line entry point."""

import os
import sys

TOOLS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "tools")
sys.path.insert(0, TOOLS)

from core import main

if __name__ == "__main__":
    main()
