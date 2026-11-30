import { FormEvent, useState } from "react";
import jacareBranco from "./assets/jacare-branco.png";
import Icone from "./Icone";
import { Tema } from "./tema";

const ERROS: Record<number, string> = {
  401: "Senha incorreta.",
  429: "Muitas tentativas erradas. Espere alguns minutos e tente de novo.",
};

// As 12 Semanas em três Etapas de 4: o desenho de marca do login.
function Trilha() {
  return (
    <div className="trilha" aria-hidden="true">
      {Array.from({ length: 12 }, (_, i) => (
        <span key={i} style={{ display: "contents" }}>
          {i > 0 && i % 4 === 0 && <span className="vao" />}
          <span className={i < 4 ? "feita" : undefined} />
        </span>
      ))}
    </div>
  );
}

export default function Login({ tema, onLogin }: { tema: Tema; onLogin: () => void }) {
  const [senha, setSenha] = useState("");
  const [visivel, setVisivel] = useState(false);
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
    <div className="th login" data-tema={tema}>
      <section className="login-marca">
        {/* O jacaré fica branco nos dois temas: o fundo oliva é o mesmo. */}
        <img src={jacareBranco} alt="Jacaré do Time Híbrido" />
        <div className="textos">
          <span className="comunidade">Comunidade Time Híbrido</span>
          <h1>
            Treino
            <br />
            Híbrido
          </h1>
        </div>
        <Trilha />
      </section>
      <div className="login-lado">
        <form className="login-form" onSubmit={entrar}>
          <div className="intro">
            <h2>Entrar</h2>
            <p>Planeje a Semana e acompanhe a evolução das cargas.</p>
          </div>
          <label htmlFor="senha" className="th-label" style={{ color: "var(--ink)" }}>
            Senha
          </label>
          <div className={`th-field${erro ? " invalid" : ""}`}>
            <Icone nome="cadeado" />
            <input
              id="senha"
              type={visivel ? "text" : "password"}
              autoComplete="current-password"
              autoFocus
              required
              value={senha}
              aria-invalid={erro ? true : undefined}
              aria-describedby={erro ? "erro-login" : undefined}
              onChange={(e) => setSenha(e.target.value)}
            />
            <button
              type="button"
              className="mostrar-senha"
              onClick={() => setVisivel(!visivel)}
              aria-label={visivel ? "Esconder senha" : "Mostrar senha"}
            >
              <Icone nome={visivel ? "olhoFechado" : "olho"} />
            </button>
          </div>
          {erro && (
            <p id="erro-login" className="mensagem-erro" role="alert">
              <Icone nome="alerta" pequeno />
              {erro}
            </p>
          )}
          <button type="submit" className="th-btn primary block" style={{ marginTop: 8 }} disabled={enviando || !senha}>
            {enviando ? "Entrando…" : "Entrar"}
          </button>
          <p className="rodape-login" style={{ marginTop: 8 }}>
            12 semanas · Base, Consolidação e Alvo.
          </p>
        </form>
      </div>
    </div>
  );
}
