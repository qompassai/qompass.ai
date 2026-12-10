# A2A Agent Card — field reference (v1.0.x)

Verified 2026-11-16 against primary sources: the specification at
a2a-protocol.org (latest = v1.0.0 text), the normative proto
`specification/a2a.proto` (package `lf.a2a.v1`), and the v1.0.1
release notes (2026-05-26, no card changes). Full research record:
`~/workspace/research_notes/a2a-agent-card-standard-20261116-1907/report.md`.

## AgentCard — exactly 14 top-level fields

REQUIRED (8): `name` (string), `description` (string),
`supportedInterfaces` (AgentInterface[], >= 1), `version` (string —
the AGENT's version), `capabilities` (AgentCapabilities),
`defaultInputModes` (string[], media types), `defaultOutputModes`
(string[]), `skills` (AgentSkill[]). Required arrays MUST contain
>= 1 element (§5.7).

Optional (6): `provider` {`organization`*, `url`* — both REQUIRED
if provider is present}, `documentationUrl`, `securitySchemes`
(map<string, SecurityScheme>), `securityRequirements`
(SecurityRequirement[]), `signatures` (AgentCardSignature[]),
`iconUrl`.

NOT in v1.0 (removed/renamed — never emit): top-level `url`,
`protocolVersion`, `preferredTransport`, `additionalInterfaces`,
`authentication`, `supportsAuthenticatedExtendedCard` (moved to
`capabilities.extendedAgentCard`), `security` (renamed
`securityRequirements`).

## AgentInterface

`url`*, `protocolBinding`* (open string; core values JSONRPC /
GRPC / HTTP+JSON; custom bindings are URIs), `protocolVersion`*
(Major.Minor for that interface), optional `tenant` (opaque;
clients MUST echo it into every request). The list is
preference-ordered; first is preferred.

## AgentCapabilities — all fields optional

`streaming` (bool), `pushNotifications` (bool), `extensions`
(AgentExtension[]), `extendedAgentCard` (bool).
**`stateTransitionHistory` was REMOVED in v1.0** — its presence
fails validation against the closed schema.

## AgentExtension

No required fields in the proto: `uri`, `description`, `required`
(bool), `params` (object). Rules: anyone may define one; the URI
identifies it and carries its version; a breaking change MUST mint
a new URI; official namespace is
`https://a2a-protocol.org/extensions/{name}/v1`; URIs are
identifiers (HTTP access not expected). Activation is via the
`A2A-Extensions` header and is off by default; `required: true`
means the agent MUST reject non-activating clients. Extensions
CANNOT add fields to core structures — custom data lives in
`metadata` maps or in extension `params`.

## AgentSkill

REQUIRED: `id`, `name`, `description`, `tags`. Optional:
`examples`, `inputModes`, `outputModes`, `securityRequirements`
(per-skill override of the card-level requirements).

## Security (§4.5)

SecurityScheme is a oneof — exactly one of:
`apiKeySecurityScheme` {`location`* (query|header|cookie), `name`*},
`httpAuthSecurityScheme` {`scheme`* (e.g. Bearer), `bearerFormat`},
`oauth2SecurityScheme` {`flows`*, `oauth2MetadataUrl`},
`openIdConnectSecurityScheme` {`openIdConnectUrl`*},
`mtlsSecurityScheme` {description only}. OAuth flows: use
authorizationCode (with `pkceRequired`), clientCredentials, or
deviceCode; `implicit` and `password` remain in the proto but are
deprecated — never use. `securityRequirements` shape:
`[{"schemes": {"<schemeName>": {"list": ["scope", ...]}}}]`
(StringList wrapper per the §8.5 sample).

## AgentCardSignature (§4.4.7)

`protected`* (base64url JWS header), `signature`* (base64url),
`header` (optional plain JSON object). Signing procedure (§8.4):
exclude `signatures`; apply proto presence/default rules (unset
optionals omitted; explicitly-set optionals kept even at default;
REQUIRED always present; default-valued non-required omitted);
canonicalize with JCS (RFC 8785); sign per JWS (RFC 7515).
Protected header MUST include `alg` and `kid`; typ SHOULD be
"JOSE"; `jku` MAY point at the key. No A2A-standard JWKS path.

## Discovery (§8)

Servers MUST make a card available. Canonical:
`https://{domain}/.well-known/agent-card.json` (IANA-registered,
permanent). The legacy `/.well-known/agent.json` was pre-0.3 only.
Other mechanisms: registries/catalogs (the spec prescribes NO
standard registry API) and direct configuration. Caching (§8.6,
SHOULD-level): Cache-Control max-age, ETag from `version` or
content hash, Last-Modified MAY; clients honour RFC 9111. The
spec is silent on the card response's Content-Type
(`application/a2a+json` is the HTTP+JSON binding's type);
application/json is common practice — UNVERIFIED as a requirement.

## Validation tooling

- JSON Schema (non-normative, generated from proto):
  https://a2a-protocol.org/latest/spec/a2a.json — Draft 2020-12,
  $defs per message, AgentCard `additionalProperties: false`. It
  does not enforce REQUIRED; proto annotations do.
- A2A Inspector (github.com/a2aproject/a2a-inspector): fetches a
  card, detects v1.0 vs v0.3, checks against the spec.
- a2a-tck (github.com/a2aproject/a2a-tck): pytest conformance kit;
  builds clients from `supportedInterfaces`; MUST/SHOULD/MAY tiers.
- Six official SDKs (Python, Go, Java, JS, .NET, Rust) with
  proto-generated types; SDK conformance lags the spec — pin
  versions and prefer the proto for truth.

## Version deltas that bite authors

- 0.3 -> 1.0: `url` + `preferredTransport` + `additionalInterfaces`
  -> `supportedInterfaces`; top-level `protocolVersion` ->
  per-interface; `security` -> `securityRequirements`; apiKey
  `in` -> `location`; `stateTransitionHistory` removed; tenant /
  multi-tenancy and Device Code + PKCE added.
- 0.2 -> 0.3: `agent.json` -> `agent-card.json`; signatures added;
  mTLS scheme; per-skill security; extended-card fetch.
- Spec errata on record: Appendix A.2.2 gives a wrong proto field
  number for extended_agent_card (proto wins); §13.3 still
  references the old `AgentCard.security` name.

---

## Worked example — the fleet profile card

```json
{
    "capabilities": {
        "extensions": [
            {
                "description": "This agent's interface is MCP over stdio, not A2A. The card is a capability manifest and discovery record, not an A2A endpoint declaration; no A2A endpoint exists for this agent. The params carry the invocation facts a client config generator needs to wire this server from the card alone.",
                "params": {
                    "implementation": "rmcp",
                    "interface": "mcp",
                    "invocation": {
                        "args": [],
                        "command": "~/.local/bin/meister",
                        "protocolEra": "2026-07-28",
                        "transport": "stdio"
                    },
                    "registryName": "ai.qompass/meister"
                },
                "required": false,
                "uri": "https://qompass.ai/extensions/mcp-interface/v1"
            }
        ],
        "pushNotifications": false,
        "streaming": false
    },
    "defaultInputModes": [
        "application/json"
    ],
    "defaultOutputModes": [
        "application/json"
    ],
    "description": "Qompass AI's SFW game maker: an MCP server (stdio transport, rmcp, MCP modern era 2026-07-28) holding authoring and project state for SFW games \u2014 scaffolding, cast and canon, systems and narrative authoring, asset routing, playtest, and release handoff \u2014 with a live lane gate that refuses NSFW and unclassified input before any authoring. This card is a discovery record and capability manifest for catalogues, registries, and client-config generators; Meister does not expose an A2A endpoint.",
    "documentationUrl": "https://github.com/qompassai/meister",
    "name": "Meister",
    "provider": {
        "organization": "Qompass AI",
        "url": "https://qompass.ai"
    },
    "skills": [
        {
            "description": "Create and inspect Qompass game projects with estate conventions in place and the project's genre pipeline pack selected at birth.",
            "id": "project-scaffolding",
            "name": "Project scaffolding",
            "tags": [
                "mcp",
                "scaffolding",
                "projects"
            ]
        },
        {
            "description": "Character identity records, identity locks at intake (silhouette, palette, proportions, thumbnail recognisability), and canon census checks.",
            "id": "cast-and-canon",
            "name": "Cast and canon",
            "tags": [
                "mcp",
                "canon",
                "characters"
            ]
        },
        {
            "description": "Scene graphs, schedules, flags, progression DAGs, economies, state machines, and minigame definitions as validated, bounded records.",
            "id": "scenes-and-systems",
            "name": "Scenes and systems authoring",
            "tags": [
                "mcp",
                "authoring",
                "systems"
            ]
        },
        {
            "description": "Dialogue as structured game data with whole-body reaction profiles, branching, and continuity effects.",
            "id": "dialogue-and-narrative",
            "name": "Dialogue and narrative creation",
            "tags": [
                "mcp",
                "dialogue",
                "narrative"
            ]
        },
        {
            "description": "Story arcs, beats, quests, character arcs, branching endings, level composition, and deterministic playtest generation from the authored graph.",
            "id": "story-plot-levels",
            "name": "Story, plot, and level making",
            "tags": [
                "mcp",
                "story",
                "levels"
            ]
        },
        {
            "description": "Rating metadata (ESRB, PEGI, IARC), age-appropriateness review records, photosafety and accessibility checks, and plain-language content summaries.",
            "id": "standards-accessibility",
            "name": "Content standards and accessibility",
            "tags": [
                "mcp",
                "accessibility",
                "ratings"
            ]
        },
        {
            "description": "Intake, hash, provenance, and keeper-chain records for media artifacts, with handoffs to lumen, eigenstyle, bloch, and fathom.",
            "id": "asset-routing",
            "name": "Asset routing and provenance",
            "tags": [
                "mcp",
                "assets",
                "provenance"
            ]
        },
        {
            "description": "Scripted playthrough definitions, deterministic replay and hash checks, screenshot specifications, and defect records tied to project state.",
            "id": "playtest-qa",
            "name": "Playtest and QA",
            "tags": [
                "mcp",
                "playtest",
                "qa"
            ]
        },
        {
            "description": "The SFW channel-target registry (Play, F-Droid, itch.io, Steam, GOG, Epic, Humble, App Store, Microsoft Store, console portals, direct web), release preparation, and publish preflight.",
            "id": "release-handoff",
            "name": "Build and release handoff",
            "tags": [
                "mcp",
                "release",
                "channels"
            ]
        },
        {
            "description": "Channel account records holding credential references and status \u2014 never values \u2014 with verification probes, expiry, and rotation tracking.",
            "id": "channel-credentials",
            "name": "Channel credentials and sessions",
            "tags": [
                "mcp",
                "credentials",
                "channels"
            ]
        }
    ],
    "supportedInterfaces": [
        {
            "protocolBinding": "https://qompass.ai/extensions/mcp-interface/v1",
            "protocolVersion": "1.0",
            "url": "~/.local/bin/meister"
        }
    ],
    "version": "0.1.0"
}
```
