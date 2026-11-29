import { FormEvent, useState } from "react";

const ERROS: Record<number, string> = {
  401: "Senha incorreta.",
  429: "Muitas tentativas erradas. Espere alguns minutos e tente de novo.",
};

export default function Login({ onLogin }: { onLogin: () => void }) {
  const [senha, setSenha] = useState("");
  const [erro, setErro] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);

  async function entrar(e: FormEvent) {
    e.preventDefault();
    setEnviando(true);
    setErro(null);
    try {
      const res = await fetch("/api/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ senha }),
      });
      if (res.ok) {
        // O cookie é Secure: fora de HTTPS o navegador o descarta sem avisar.
        const sessao = await fetch("/api/sessao");
        if (sessao.ok) return onLogin();
        return setErro("O navegador não guardou a sessão. Acesse pelo endereço com HTTPS.");
      }
      setErro(ERROS[res.status] ?? "Não foi possível entrar. Tente de novo.");
    } catch {
      setErro("Sem conexão com o servidor.");
    } finally {
      setEnviando(false);
    }
  }

  return (
    <form className="login" onSubmit={entrar}>
      <label htmlFor="senha">Senha</label>
      <input
        id="senha"
        type="password"
        autoComplete="current-password"
        autoFocus
        required
        value={senha}
        onChange={(e) => setSenha(e.target.value)}
      />
      <button type="submit" disabled={enviando || !senha}>
        {enviando ? "Entrando…" : "Entrar"}
      </button>
      {erro && (
        <p className="erro" role="alert">
          {erro}
        </p>
      )}
    </form>
  );
}
