"use client";
import { useState } from "react";
import type { Copy } from "./content";

/** Sur téléphone, l’installateur Windows ne sert à rien : on propose d’envoyer la page à son PC. Masqué par le CSS ailleurs. */
export default function Send({ t }: { t: Copy }) {
  const [said, setSaid] = useState("");
  const send = async () => {
    const url = location.origin + location.pathname;
    try {
      if (navigator.share) await navigator.share({ title: "NovyDeck", url });
      else { await navigator.clipboard.writeText(url); setSaid(t.sent); }
    } catch (e) { if ((e as Error).name !== "AbortError") setSaid(url); }
  };
  return (
    <div className="send">
      <button type="button" className="btn" onClick={send}>{t.send}</button>
      <p role="status">{said}</p>
    </div>
  );
}
