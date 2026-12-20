interface Env {
  DB: D1Database;
}

interface Entry {
  kind: string;
  uid: string;
  data: string;
}

interface Auth {
  session: number;
  user: number;
}

const ITERATIONS = 100_000;
const SESSION_MS = 365 * 24 * 3600 * 1000;
const SEEN_EVERY_MS = 3600 * 1000;
const MAX_FAILS = 10;
const FAIL_WINDOW_MS = 15 * 60 * 1000;
const PAGE = 1000;
const MAX_PUSH = 500;
const KINDS = new Set(["attempt", "review", "exam", "lesson"]);
const DUMMY_SALT = new Uint8Array(16);

class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
  ) {
    super(code);
  }
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const { pathname } = new URL(req.url);
    try {
      if (req.method === "POST" && pathname === "/v1/login") return await login(req, env);
      if (req.method === "POST" && pathname === "/v1/logout") return await logout(req, env);
      if (req.method === "POST" && pathname === "/v1/sync") return await sync(req, env);
      if (req.method === "GET" && pathname === "/v1/me") return await me(req, env);
      return json({ error: "not_found" }, 404);
    } catch (e) {
      if (e instanceof HttpError) return json({ error: e.code }, e.status);
      console.error(e);
      return json({ error: "server" }, 500);
    }
  },
} satisfies ExportedHandler<Env>;

async function login(req: Request, env: Env): Promise<Response> {
  const ip = req.headers.get("CF-Connecting-IP") ?? "local";
  const now = Date.now();
  const fails = await env.DB.prepare("SELECT COUNT(*) AS n FROM login_fail WHERE ip = ? AND at > ?")
    .bind(ip, now - FAIL_WINDOW_MS)
    .first<{ n: number }>();
  if ((fails?.n ?? 0) >= MAX_FAILS) throw new HttpError(429, "too_many_attempts");

  const body = await readJson(req);
  const name = text(body.user, 64).trim().toLowerCase();
  const password = text(body.password, 256);
  const device = text(body.device ?? "", 64).trim() || "dispositivo";

  const user = await env.DB.prepare("SELECT id, name, pass FROM user WHERE name = ?")
    .bind(name)
    .first<{ id: number; name: string; pass: string }>();
  const ok = user ? await verify(password, user.pass) : (await derive(password, DUMMY_SALT, ITERATIONS), false);
  if (!user || !ok) {
    await env.DB.batch([
      env.DB.prepare("INSERT INTO login_fail (ip, at) VALUES (?, ?)").bind(ip, now),
      env.DB.prepare("DELETE FROM login_fail WHERE at <= ?").bind(now - FAIL_WINDOW_MS),
    ]);
    throw new HttpError(401, "bad_credentials");
  }

  const token = randomToken();
  await env.DB.prepare("INSERT INTO session (token, user_id, device, created, seen) VALUES (?, ?, ?, ?, ?)")
    .bind(await sha256(token), user.id, device, now, now)
    .run();
  return json({ token, user: user.name });
}

async function logout(req: Request, env: Env): Promise<Response> {
  const token = bearer(req);
  if (token) await env.DB.prepare("DELETE FROM session WHERE token = ?").bind(await sha256(token)).run();
  return json({ ok: true });
}

async function me(req: Request, env: Env): Promise<Response> {
  const auth = await authenticate(req, env);
  const row = await env.DB.prepare(
    "SELECT u.name AS user, (SELECT COUNT(*) FROM entry WHERE user_id = u.id) AS entries, (SELECT COUNT(*) FROM session WHERE user_id = u.id) AS devices FROM user u WHERE u.id = ?",
  )
    .bind(auth.user)
    .first();
  return json(row);
}

async function sync(req: Request, env: Env): Promise<Response> {
  const auth = await authenticate(req, env);
  const body = await readJson(req);
  const cursor = Number.isSafeInteger(body.cursor) && (body.cursor as number) >= 0 ? (body.cursor as number) : 0;
  const rows = Array.isArray(body.rows) ? body.rows : [];
  if (rows.length > MAX_PUSH) throw new HttpError(413, "too_many_rows");

  const incoming = rows.map(entry);
  if (incoming.length > 0) {
    const insert = env.DB.prepare(
      "INSERT INTO entry (user_id, kind, uid, data, session) VALUES (?, ?, ?, ?, ?) ON CONFLICT (user_id, kind, uid) DO NOTHING",
    );
    await env.DB.batch(incoming.map((r) => insert.bind(auth.user, r.kind, r.uid, r.data, auth.session)));
  }

  const { results } = await env.DB.prepare(
    "SELECT seq, kind, uid, data, session FROM entry WHERE user_id = ? AND seq > ? ORDER BY seq LIMIT ?",
  )
    .bind(auth.user, cursor, PAGE + 1)
    .all<{ seq: number; kind: string; uid: string; data: string; session: number }>();
  const page = results.slice(0, PAGE);
  return json({
    cursor: page.length > 0 ? page[page.length - 1].seq : cursor,
    more: results.length > PAGE,
    rows: page.filter((r) => r.session !== auth.session).map(({ kind, uid, data }) => ({ kind, uid, data })),
  });
}

async function authenticate(req: Request, env: Env): Promise<Auth> {
  const token = bearer(req);
  if (!token) throw new HttpError(401, "no_session");
  const hash = await sha256(token);
  const row = await env.DB.prepare("SELECT id, user_id, seen FROM session WHERE token = ?")
    .bind(hash)
    .first<{ id: number; user_id: number; seen: number }>();
  if (!row) throw new HttpError(401, "no_session");
  const now = Date.now();
  if (now - row.seen > SESSION_MS) {
    await env.DB.prepare("DELETE FROM session WHERE id = ?").bind(row.id).run();
    throw new HttpError(401, "no_session");
  }
  if (now - row.seen > SEEN_EVERY_MS) {
    await env.DB.prepare("UPDATE session SET seen = ? WHERE id = ?").bind(now, row.id).run();
  }
  return { session: row.id, user: row.user_id };
}

function entry(value: unknown): Entry {
  if (typeof value !== "object" || value === null) throw new HttpError(400, "bad_row");
  const r = value as Record<string, unknown>;
  const kind = text(r.kind, 16);
  if (!KINDS.has(kind)) throw new HttpError(400, "bad_kind");
  const uid = text(r.uid, 80);
  const data = text(r.data, 4096);
  if (uid === "" || data === "") throw new HttpError(400, "bad_row");
  return { kind, uid, data };
}

function bearer(req: Request): string | null {
  const m = /^Bearer\s+(\S+)$/.exec(req.headers.get("Authorization") ?? "");
  return m ? m[1] : null;
}

async function readJson(req: Request): Promise<Record<string, unknown>> {
  try {
    const v = await req.json();
    if (typeof v === "object" && v !== null && !Array.isArray(v)) return v as Record<string, unknown>;
  } catch {}
  throw new HttpError(400, "bad_json");
}

function text(v: unknown, max: number): string {
  if (typeof v !== "string" || v.length > max) throw new HttpError(400, "bad_field");
  return v;
}

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json; charset=utf-8" } });
}

async function derive(password: string, salt: Uint8Array, iterations: number): Promise<Uint8Array> {
  const key = await crypto.subtle.importKey("raw", new TextEncoder().encode(password), "PBKDF2", false, ["deriveBits"]);
  const bits = await crypto.subtle.deriveBits({ name: "PBKDF2", hash: "SHA-256", salt, iterations }, key, 256);
  return new Uint8Array(bits);
}

async function verify(password: string, stored: string): Promise<boolean> {
  const [alg, iterations, salt, hash] = stored.split("$");
  if (alg !== "pbkdf2-sha256" || !salt || !hash) return false;
  const expected = fromBase64(hash);
  const got = await derive(password, fromBase64(salt), Number(iterations));
  return got.length === expected.length && crypto.subtle.timingSafeEqual(got, expected);
}

async function sha256(s: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

function randomToken(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(32));
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function fromBase64(s: string): Uint8Array {
  return Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
}
