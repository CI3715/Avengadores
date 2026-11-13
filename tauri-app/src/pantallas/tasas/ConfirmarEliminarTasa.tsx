// ConfirmarEliminarTasa.tsx — Ventana "¿Eliminar esta tasa?" que se muestra antes de eliminar una tasa.
// La usan la tabla de "Monedas y tasas" y el historial de una fuente. Eliminar no modifica ningún movimiento ni saldo.
import { useState } from "react";
import Modal from "../../componentes/comunes/Modal";
import MensajeError from "../../componentes/comunes/MensajeError";
import { valorTasaParaMostrar } from "./valorTasa";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import type { ErrorApp } from "../../tipos/errores";

interface ConfirmarEliminarTasaProps {
  tasa: TasaHistorialDto;                       // tasa que se va a eliminar
  simboloDestino: string;                       // ej. "Bs.", por si el núcleo no envía el valor formateado
  onEliminar: (tasaId: string) => Promise<void>;
  onCerrar: () => void;
}

function ConfirmarEliminarTasa({ tasa, simboloDestino, onEliminar, onCerrar }: ConfirmarEliminarTasaProps) {
  const [eliminando, setEliminando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Elimina la tasa; si el núcleo lo rechaza, el mensaje se muestra en la misma ventana
  async function confirmar() {
    setEliminando(true);
    setError(null);
    try {
      await onEliminar(tasa.id);
      onCerrar();
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setEliminando(false);
    }
  }

  return (
    <Modal
      titulo="¿Eliminar esta tasa?"
      subtitulo={`${tasa.fuente} · ${tasa.moneda_origen} → ${tasa.moneda_destino} · ${valorTasaParaMostrar(tasa, simboloDestino)} · ${formatearFecha(tasa.fecha)}`}
      onCerrar={onCerrar}
      bloqueado={eliminando}
      pie={
        <>
          <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={eliminando}>
            Cancelar
          </button>
          <button type="button" className="boton boton--peligro" onClick={confirmar} disabled={eliminando}>
            {eliminando ? "Eliminando…" : "Eliminar tasa"}
          </button>
        </>
      }
    >
      {error && <MensajeError mensaje={error} />}
      <p className="texto-explicativo">
        No se modifica ningún movimiento ni saldo: los movimientos nunca guardan una conversión.
        Si era la tasa vigente de esta fuente, se usará la anterior.
      </p>
    </Modal>
  );
}

export default ConfirmarEliminarTasa
