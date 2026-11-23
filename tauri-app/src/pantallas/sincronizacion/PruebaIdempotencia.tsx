// PruebaIdempotencia.tsx — "Prueba de idempotencia (solo demo)" de la pantalla Sincronización (Entrega 7 §2.8, paso 3).
// Sirve para la demostración: vuelve a leer los cambios del servidor desde el cursor 0 y muestra que ninguna parte
// se aplica dos veces. No es un ajuste para el usuario: va dentro de un desplegable cerrado y pide confirmación.
// No borra movimientos ni saldos; Rust ignora cada parte que ya estaba en el libro.
import { useState } from "react";
import Icono from "../../componentes/comunes/Icono";
import Modal from "../../componentes/comunes/Modal";
import MensajeError from "../../componentes/comunes/MensajeError";
import { reiniciarCursorSincronizacion } from "../../servicios/sincronizacionServicio";
import { useSincronizacion } from "../../hooks/useSincronizacion";
import type { ResultadoSincronizacionDto } from "../../tipos/sincronizacion";
import type { ErrorApp } from "../../tipos/errores";

interface PruebaIdempotenciaProps {
  deshabilitada: boolean; // sin conexión o mientras ya se está sincronizando
}

function PruebaIdempotencia({ deshabilitada }: PruebaIdempotenciaProps) {
  const { sincronizar } = useSincronizacion();
  const [confirmando, setConfirmando] = useState(false);
  const [probando, setProbando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [resultado, setResultado] = useState<ResultadoSincronizacionDto | null>(null);

  async function releer() {
    setProbando(true);
    setError(null);
    setResultado(null);
    try {
      await reiniciarCursorSincronizacion();
    } catch (e) {
      // El cursor no cambió: se queda la ventana abierta con el motivo
      setError((e as ErrorApp).mensaje);
      setProbando(false);
      return;
    }
    const respuesta = await sincronizar();
    setProbando(false);
    setConfirmando(false);
    if (respuesta) {
      setResultado(respuesta);
    } else {
      setError("No se pudo terminar la relectura. Revisa el estado de arriba y vuelve a intentarlo.");
    }
  }

  return (
    <details className="tarjeta prueba-idempotencia">
      <summary>
        <Icono nombre="recargar" tamano={16} />
        Prueba de idempotencia (solo demo)
        <Icono nombre="abajo" tamano={16} className="prueba-idempotencia-flecha" />
      </summary>

      <p>Vuelve a leer los cambios desde el cursor 0. Ninguna parte que ya esté en tu libro se descuenta otra vez.</p>
      <button
        type="button"
        className="boton boton--secundario boton-chico"
        onClick={() => {
          setError(null);
          setConfirmando(true);
        }}
        disabled={deshabilitada || probando}
      >
        Releer desde el cursor 0
      </button>

      {error && !confirmando && <MensajeError mensaje={error} />}

      {/* Resultado de la prueba */}
      {resultado && (
        <div className="prueba-resultado" role="status">
          <dl>
            <div>
              <dt>Eventos releídos</dt>
              <dd>{resultado.eventos_procesados}</dd>
            </div>
            <div>
              <dt>Duplicados ignorados</dt>
              <dd>{resultado.duplicados_ignorados}</dd>
            </div>
            <div>
              <dt>Movimientos nuevos</dt>
              <dd>{resultado.movimientos_nuevos}</dd>
            </div>
          </dl>
          <p>Los movimientos que ya estaban en tu libro no se tocaron.</p>
        </div>
      )}

      {/* Confirmación con el texto que pide la entrega */}
      {confirmando && (
        <Modal
          titulo="Releer desde el inicio"
          etiqueta="Solo demo"
          onCerrar={() => setConfirmando(false)}
          bloqueado={probando}
          pie={
            <>
              <button type="button" className="boton boton--secundario" onClick={() => setConfirmando(false)} disabled={probando}>
                Cancelar
              </button>
              <button type="button" className="boton boton--primario" onClick={releer} disabled={probando}>
                {probando ? "Releyendo…" : "Continuar"}
              </button>
            </>
          }
        >
          {error && <MensajeError mensaje={error} />}
          <p className="texto-explicativo">
            Se volverán a consultar las partes desde el inicio. No se borrarán tus movimientos ni se volverán a descontar
            gastos ya aplicados. ¿Continuar?
          </p>
        </Modal>
      )}
    </details>
  );
}

export default PruebaIdempotencia
