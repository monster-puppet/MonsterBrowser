"""Spawn the MCP server and run a minimal client handshake to confirm it
starts and lists the expected tools. Not part of the deliverable surface."""
import asyncio
import os
import sys

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


async def main() -> int:
    here = os.path.dirname(os.path.abspath(__file__))
    py = os.path.join(here, ".venv", "Scripts", "python.exe")
    params = StdioServerParameters(command=py, args=[os.path.join(here, "server.py")])
    async with stdio_client(params) as (r, w):
        async with ClientSession(r, w) as session:
            await session.initialize()
            tools = await session.list_tools()
            names = sorted(t.name for t in tools.tools)
            print("TOOLS:", names)
            expected = {
                "launch", "close", "screenshot", "list_windows",
                "get_window_text", "get_window_info", "send_chord",
                "send_keys", "click", "wait_for_window",
            }
            missing = expected - set(names)
            extra = set(names) - expected
            if missing:
                print("MISSING:", missing)
                return 1
            if extra:
                print("EXTRA:", extra)
            print("OK")
            return 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
