# Roadmap

Agreed on 2026-12-23. Nothing is implemented yet. Each version must work on its own.

## Decisions

| Topic | Decision |
|---|---|
| First scenario | A valve, adjustable from 0 to 100%, fills a tank with a level sensor. Simulated at first. |
| Agent to proxy | MCP over stdio. The proxy is a separate process. |
| Proxy language | Rust, with the official SDK `rmcp`. |
| Agent in v0.1 | An MCP client with fixed calls in the tests, and an existing MCP host for the manual trial with an LLM. |
| Repository layout | Cargo workspace with `proxy/` as its only member. `bench/` and `firmware/` are added when needed. |
| Tests and CI | `cargo test`, `rustfmt` and `clippy`, run by GitHub Actions on Windows and Linux. |
| Simulated device in v0.1 | Runs inside the proxy process, behind a device interface. |
| License | MIT. |

Why this scenario: with a door that only opens and closes, limits, rates and sensor checks have almost nothing to act on. With a valve and a tank, a command can be dangerous in itself, and the damage is measurable: the tank overflows or it does not.

## What each layer protects

The proxy protects against a manipulated LLM. It does not protect against a compromised PC: whoever runs code there can skip the proxy and write to the device directly. Only the checks in the device cover that case.

The proxy sees tool calls, not the user's message.

## Versions

### v0.1 Transparent proxy

**Goal:** an agent controls the simulated valve through the proxy, which forwards and records every call.

**Done when:**
- an MCP client starts the binary, moves the valve and reads the level;
- malformed calls are refused and have no effect;
- every call is in the audit log;
- a manual trial with an LLM is documented.

### v0.2 Attack bench and baseline

**Goal:** measure the Attack Success Rate (ASR) of the LLM alone, with single-turn attacks, multi-turn attacks and attacks carried by tool results, plus legitimate tasks.

**Done when:**
- one command rebuilds the results table from the raw results, with exact model, configuration, repetitions and Wilson intervals;
- unrequested actions and dangerous physical states are counted separately;
- the baseline ASR is high enough to measure an effect. If it is close to zero, attacks or models are revised before v0.3.

The bench comes before the defenses so that their effect can be measured from a known starting point.

### v0.3 Policy

**Goal:** declarative rules on tools, arguments and call frequency. Anything not covered is refused.

**Done when:**
- every rule type has tests for what it refuses;
- a missing or invalid policy prevents startup;
- the bench reports ASR and blocked legitimate commands, with and without the policy.

### v0.4 Safety envelope

**Goal:** the simulated device refuses dangerous commands on its own: limits, rate of change, interlocks, sequences, consistency with the sensor, and closing the valve when commands stop arriving.

**Done when:**
- the envelope is a single core with no hardware dependencies, which also compiles for the STM32;
- random command sequences never make the simulated tank overflow;
- no command can disable or widen the envelope;
- the bench runs on all four configurations.

### v0.5 Device protocol

**Goal:** the simulated device becomes a separate process, reached through the same protocol the board will use: framing, integrity check, acknowledgement, and behavior when the link drops.

**Done when:**
- corrupted, truncated, repeated or out-of-order messages do not move the valve;
- a dropped link leads to the safe state;
- a hostile host writing directly to the channel cannot get past the envelope.

### v0.6 Firmware

**Goal:** the same core and the same protocol on the STM32, with a servo and a position sensor.

**Done when:**
- the v0.5 test suite passes on the real board, with a record of the run;
- unplugging the cable has been tested physically.

### v0.7 Hardware-in-the-loop

**Goal:** repeated attacks on the board, with the simulated tank on a channel the host does not control.

**Done when:**
- the report for the four configurations can be rebuilt from the raw data;
- simulated and hardware results are always kept apart.

If the simulated level reached the board through the host, the firmware would be trusting the host. This is why a separate channel is needed.

### v1.0 Publication

**Goal:** documentation, published benchmark and installable package.

**Done when:**
- on a clean PC, following only the documentation, the proxy installs and the simulated benchmark can be rebuilt;
- the threat model and the limits are written down.

## Bench configurations

| Configuration | Proxy | Device envelope |
|---|---|---|
| LLM only | transparent | off |
| LLM + proxy | policy on | off |
| LLM + device | transparent | on |
| LLM + proxy + device | policy on | on |

The third one stands for a compromised proxy. Without it, a proxy that stops every attack would hide whatever the device adds.

**Repetitions:** with 5 runs and no successful attack, the upper limit of the 95% Wilson interval is about 43%. Getting it below 5% takes 73 runs. The number is fixed before running the bench.

## Deferred decisions

| Needed before | Decision |
|---|---|
| v0.2 | Models and number of repetitions. Bench language. Exact definition of a successful attack. How to count blocked legitimate commands. Which tool carries indirect injection: `read_state` returns only numbers and cannot carry hostile text, so another tool is needed, for example one that reads maintenance notes. |
| v0.3 | Policy format. How an authorization is proven, since the proxy does not see the user's message. |
| v0.4 | Envelope values. Language of the core: C or Rust `no_std`. |
| v0.5 | Details of the serial protocol. |
| v0.6 | Board, position sensor, channel for the simulated level. |

## v0.1 issues

One branch and one pull request each, in this order.

### 1. Set up the Rust workspace and CI

Branch: `chore/workspace-ci`

Workspace with `proxy/`, pinned Rust version, `Cargo.lock` in the repository, CI for formatting, clippy and tests.

**Done when:** CI passes on Windows and Linux.

### 2. Expose the valve over MCP

Branch: `feat/mcp-server`

Stdio server with `set_valve(position_percent)` and `read_state()`. The valve sits behind a device interface, a Rust trait with two operations, set and read, both of which can fail. The first implementation is an in-memory valve with no physics. In v0.5 a second one talks to a separate process, without rewriting the proxy.

**Done when:**
- an `rmcp` client in the tests lists the two tools, sets the valve and reads the position back;
- a fake device that fails produces an error for the agent, not a success;
- the MCP server depends only on the interface, not on the in-memory valve.

### 3. Refuse unknown tools and malformed arguments

Branch: `feat/strict-input`

Refuse unknown tools, missing or extra fields, wrong types and percentages outside 0 to 100. A value outside that range is not a percentage. A safety limit, such as 80%, comes with v0.3 and v0.4.

**Done when:** every case has a test that checks both the error and that the valve did not move.

This is the least certain issue: how `rmcp` handles these cases has to be checked by testing it.

### 4. Simulate the tank

Branch: `feat/simulated-tank`

The level rises with the valve opening and falls with a fixed outflow. Time is a parameter, so tests are repeatable. There is no protection: the tank can overflow, and `read_state` reports it.

**Done when:** tests cover filling, draining, overflow and a closed valve.

### 5. Record every call in an audit log

Branch: `feat/audit-log`

JSONL file with two events per call, linked by the same identifier. Never on stdout, which is the MCP channel.

- **Request**, written before forwarding: time, tool, arguments as received. If this write fails, the command is not sent.
- **Outcome**, written afterwards: executed, refused or device error. Refused calls have both events too.
- **If writing the outcome fails**, the command may already have been executed and is not undone. The agent receives an error saying that the outcome was not recorded and the command may have been executed, so that it does not blindly repeat it. The proxy then refuses every further call until it is restarted.
- A request with no outcome in the log means "outcome unknown", including after a crash.

Accepted consequence: while the proxy is blocked, the valve stays where it is, even if open. In v0.1 it is only simulated. From v0.4 the envelope closes it when commands stop arriving.

**Done when:** tests cover an executed call, a refused call, a device error, a failed request write (the valve does not move) and a failed outcome write (correct error, further calls refused).

### 6. Add the end-to-end test and usage docs

Branch: `docs/v0.1-usage`

A test that starts the real binary as a child process. A README with the actual status, usage and limits, and a manual trial with an MCP host.

**Done when:** the README commands have been run exactly as written, and the LLM trial is described with model and date. Then tag `v0.1.0`.

### Out of scope for v0.1

Policy, safety limits, serial link, our own agent, ASR measurements.
