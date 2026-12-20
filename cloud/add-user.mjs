import { pbkdf2Sync, randomBytes } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ITERATIONS = 100_000;
const here = dirname(fileURLToPath(import.meta.url));
const target = process.argv.includes("--local") ? "--local" : "--remote";

let pending = "";

function ask(question, hidden = false) {
  return new Promise((resolve) => {
    const stdin = process.stdin;
    process.stdout.write(question);
    let value = "";
    const finish = () => {
      stdin.setRawMode?.(false);
      stdin.pause();
      stdin.off("data", onData);
      process.stdout.write("\n");
      resolve(value);
    };
    const consume = () => {
      while (pending.length > 0) {
        const ch = pending[0];
        pending = pending.slice(1);
        if (ch === "\r" || ch === "\n") {
          if (ch === "\r" && pending[0] === "\n") pending = pending.slice(1);
          finish();
          return true;
        }
        if (ch === "\u0003") {
          process.stdout.write("\n");
          process.exit(130);
        }
        if (ch === "\u007f" || ch === "\b") {
          if (value.length > 0) {
            value = value.slice(0, -1);
            if (!hidden) process.stdout.write("\b \b");
          }
          continue;
        }
        value += ch;
        if (!hidden) process.stdout.write(ch);
      }
      return false;
    };
    const onData = (chunk) => {
      pending += chunk;
      consume();
    };
    if (consume()) return;
    stdin.setRawMode?.(true);
    stdin.setEncoding("utf8");
    stdin.on("data", onData);
    stdin.resume();
  });
}

const name = (await ask("Usuario: ")).trim().toLowerCase();
if (!/^[a-z0-9._@-]{1,64}$/.test(name)) {
  console.error("El usuario solo puede llevar letras sin tilde, números y . _ @ -");
  process.exit(1);
}
const password = await ask("Contraseña: ", true);
if (password.length < 8) {
  console.error("La contraseña debe tener al menos 8 caracteres.");
  process.exit(1);
}
if ((await ask("Repite la contraseña: ", true)) !== password) {
  console.error("Las contraseñas no coinciden.");
  process.exit(1);
}

const salt = randomBytes(16);
const hash = pbkdf2Sync(password, salt, ITERATIONS, 32, "sha256");
const stored = `pbkdf2-sha256$${ITERATIONS}$${salt.toString("base64")}$${hash.toString("base64")}`;
const sql = [
  `INSERT INTO user (name, pass, created) VALUES ('${name}', '${stored}', ${Date.now()}) ON CONFLICT(name) DO UPDATE SET pass = excluded.pass;`,
  `DELETE FROM session WHERE user_id = (SELECT id FROM user WHERE name = '${name}');`,
].join("\n");

const dir = mkdtempSync(join(tmpdir(), "oxide-study-"));
const file = join(dir, "user.sql");
try {
  writeFileSync(file, sql, { mode: 0o600 });
  execFileSync(process.execPath, [join(here, "node_modules/wrangler/bin/wrangler.js"), "d1", "execute", "oxide-study", target, "--file", file, "--yes"], {
    cwd: here,
    env: { ...process.env, WRANGLER_HIDE_BANNER: "true" },
    stdio: ["ignore", "ignore", "inherit"],
  });
  console.log(`Listo: la cuenta «${name}» ya puede entrar. Si ya existía, se ha cambiado la contraseña y se han cerrado sus sesiones.`);
} finally {
  rmSync(dir, { recursive: true, force: true });
}
