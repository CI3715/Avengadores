// FormularioCorreccion.tsx — Ventana "Corregir movimiento" (RF-LIB-06): muestra el movimiento original y pide el monto correcto.
// El núcleo registra un ajuste por la diferencia; el original nunca se edita ni se borra (INV-04).
// Si el movimiento no debió existir, el monto correcto es 0.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import { formatearFecha } from "../../utilidades/fechas";
import type { DetalleCuentaDto } from "../../tipos/cuenta";
import type { CorregirMovimientoPayload, MovimientoDetalleDto } from "../../tipos/movimiento";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioMovimiento.css";

// Nombres con los que el núcleo puede indicar que el error es del monto
const CAMPOS_MONTO = ["monto", "nuevo_monto"];
const ID_FORMULARIO = "formulario-correccion";

interface FormularioCorreccionProps {
  cuenta: DetalleCuentaDto;          // cuenta del movimiento (para el símbolo de la moneda)
  movimiento: MovimientoDetalleDto;  // movimiento original que se va a corregir
  onCorregir: (payload: CorregirMovimientoPayload) => Promise<unknown>;
  onCerrar: () => void;
}

function FormularioCorreccion({ cuenta, movimiento, onCorregir, onCerrar }: FormularioCorreccionProps) {
  const [montoCorrecto, setMontoCorrecto] = useState("");
  const [errorMonto, setErrorMonto] = useState<string | null>(null);
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    setErrorMonto(null);
    setErrorGeneral(null);

    // Aquí el campo vacío no se toma como 0: corregir a 0 debe ser una decisión explícita
    if (montoCorrecto === "") {
      setErrorMonto("Escribe el monto correcto. Si el movimiento no debió existir, escribe 0.");
      return;
    }

    // Pasar el monto escrito ("50,00") al formato del núcleo ("50.00")
    const montoNucleo = entradaMontoParaNucleo(montoCorrecto);
    if (montoNucleo === null) {
      setErrorMonto("Escribe un número válido, por ejemplo 50,00.");
      return;
    }

    // Solo se corrige el monto; categoría, nota y fecha se dejan como están
    setGuardando(true);
    try {
      await onCorregir({
        cuenta_id: cuenta.cuenta_id,
        movimiento_original_id: movimiento.id,
        nuevo_monto: montoNucleo,
        nueva_categoria_id: null,
        nueva_descripcion: null,
        nueva_fecha: null,
      });
      onCerrar();
    } catch (error) {
      // Error del monto debajo del campo; cualquier otro, arriba del formulario
      const { campo, mensaje } = error as ErrorApp;
      if (campo && CAMPOS_MONTO.includes(campo)) {
        setErrorMonto(mensaje);
      } else {
        setErrorGeneral(mensaje);
      }
    } finally {
      setGuardando(false);
    }
  }

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={guardando}>
        {guardando ? "Guardando…" : "Registrar corrección"}
      </button>
    </>
  );

  return (
    <Modal
      titulo="Corregir movimiento"
      subtitulo="El movimiento original no se borra: se registra un ajuste por la diferencia."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      <form id={ID_FORMULARIO} className="formulario-movimiento" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}

        {/* Resumen del movimiento que se está corrigiendo */}
        <div className="resumen-movimiento">
          <p className="resumen-movimiento-titulo">
            {movimiento.tipo} · {movimiento.categoria_nombre}
          </p>
          <p className="resumen-movimiento-detalle">
            {formatearFecha(movimiento.fecha)}
            {movimiento.descripcion && ` · ${movimiento.descripcion}`}
          </p>
          <p className="resumen-movimiento-monto">
            Monto actual: <strong className="monto">{movimiento.monto_vigente_formateado ?? movimiento.monto_formateado}</strong>
          </p>
        </div>

        <CampoFormulario
          etiqueta="Monto correcto"
          htmlFor="correccion-monto"
          error={errorMonto}
          ayuda="Si el movimiento no debió existir (por ejemplo, se anotó dos veces), escribe 0."
        >
          <div className="campo-monto">
            <span className="campo-monto-simbolo">{cuenta.simbolo_moneda}</span>
            <input
              id="correccion-monto"
              type="text"
              inputMode="decimal"
              className="monto"
              placeholder="0,00"
              value={montoCorrecto}
              onChange={(e) => {
                setMontoCorrecto(limpiarEntradaMonto(e.target.value));
                setErrorMonto(null);
                setErrorGeneral(null);
              }}
              disabled={guardando}
              autoFocus
            />
          </div>
        </CampoFormulario>
      </form>
    </Modal>
  );
}

export default FormularioCorreccion;
