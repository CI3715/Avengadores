import { useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Modal from "../../componentes/comunes/Modal";
import { useFechaContable } from "../../hooks/useFechaContable";
import { definirPresupuestoMensual, quitarPresupuestoMensual } from "../../servicios/categorias";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import type { ErrorApp } from "../../tipos/errores";
import type { PresupuestoMesResumen } from "../../tipos/sugerenciasTipos";

export type AccionPresupuesto =
  | { tipo: "definir"; presupuesto?: PresupuestoMesResumen }
  | { tipo: "quitar"; presupuesto: PresupuestoMesResumen };

interface ModalPresupuestoProps {
  accion: AccionPresupuesto;
  opciones: { id: string; etiqueta: string }[];
  monedaBase: string | null;
  onCerrar: () => void;
  onGuardar: (mensaje: string) => void;
}

const ID_FORMULARIO = "formulario-presupuesto";

export default function ModalPresupuesto({ accion, opciones, monedaBase, onCerrar, onGuardar }: ModalPresupuestoProps) {
  const { mesContable } = useFechaContable();
  const presupuesto = accion.presupuesto;
  const quitando = accion.tipo === "quitar";
  const cambioMoneda = Boolean(presupuesto && presupuesto.moneda !== monedaBase);
  const [categoriaId, setCategoriaId] = useState(presupuesto?.categoria_id ?? "");
  const [monto, setMonto] = useState(presupuesto && !cambioMoneda ? presupuesto.monto_limite.replace(".", ",") : "");
  const [umbral, setUmbral] = useState(String(presupuesto?.umbral_porcentaje ?? 80));
  const [error, setError] = useState<ErrorApp | null>(null);
  const [guardando, setGuardando] = useState(false);

  async function enviar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (guardando) return;
    setError(null);

    if (presupuesto && presupuesto.anio_mes !== mesContable) {
      setError({ campo: null, mensaje: "Cambió el mes vigente. Cierra el formulario y vuelve a consultar." });
      return;
    }

    if (accion.tipo === "quitar") {
      setGuardando(true);
      try {
        await quitarPresupuestoMensual({ categoriaId: accion.presupuesto.categoria_id });
        onGuardar("Presupuesto quitado.");
      } catch (e) {
        setError(e as ErrorApp);
      } finally {
        setGuardando(false);
      }
      return;
    }

    if (!monedaBase) return;
    const montoLimite = entradaMontoParaNucleo(monto);
    if (monto === "" || montoLimite === null) {
      setError({ campo: "monto_limite", mensaje: "Indica el monto límite, por ejemplo 60000,00." });
      return;
    }
    if (!/^[1-9]\d?$/.test(umbral)) {
      setError({ campo: "umbral_porcentaje", mensaje: "Indica un porcentaje entero entre 1 y 99." });
      return;
    }

    setGuardando(true);
    try {
      // Sin anio_mes, Rust usa su mes vigente.
      await definirPresupuestoMensual({ categoriaId, montoLimite, umbralPorcentaje: Number(umbral) });
      onGuardar(presupuesto ? "Presupuesto actualizado." : "Presupuesto creado.");
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

  const campos = presupuesto ? ["monto_limite", "umbral_porcentaje"] : ["categoria_id", "monto_limite", "umbral_porcentaje"];

  return (
    <Modal
      titulo={quitando ? "Quitar presupuesto" : presupuesto ? "Modificar presupuesto" : "Nuevo presupuesto"}
      subtitulo={presupuesto?.nombre_categoria}
      onCerrar={onCerrar}
      bloqueado={guardando}
      pie={
        <>
          <button type="button" className="boton boton--secundario" autoFocus={quitando} onClick={onCerrar} disabled={guardando}>
            Cancelar
          </button>
          <button
            type="submit"
            form={ID_FORMULARIO}
            className={quitando ? "boton boton--peligro" : "boton boton--primario"}
            disabled={guardando || (!quitando && !monedaBase)}
          >
            {guardando ? "Guardando…" : quitando ? "Quitar presupuesto" : "Guardar presupuesto"}
          </button>
        </>
      }
    >
      <form id={ID_FORMULARIO} className="presupuesto-formulario" onSubmit={enviar} noValidate>
        {error && (quitando || !error.campo || !campos.includes(error.campo)) && <MensajeError mensaje={error.mensaje} />}
        {quitando ? (
          <p className="texto-explicativo">
            Se quitará el límite desde el mes vigente. Los meses anteriores y sus movimientos se conservarán.
          </p>
        ) : (
          <>
            {!presupuesto && (
              <CampoFormulario etiqueta="Categoría de gasto" htmlFor="presupuesto-categoria" error={error?.campo === "categoria_id" ? error.mensaje : null}>
                <select
                  id="presupuesto-categoria"
                  value={categoriaId}
                  onChange={(e) => { setCategoriaId(e.target.value); setError(null); }}
                  disabled={guardando}
                  autoFocus
                >
                  <option value="">Selecciona una categoría o subcategoría</option>
                  {opciones.map((opcion) => <option key={opcion.id} value={opcion.id}>{opcion.etiqueta}</option>)}
                </select>
              </CampoFormulario>
            )}

            <CampoFormulario
              etiqueta="Monto límite"
              htmlFor="presupuesto-limite"
              error={error?.campo === "monto_limite" ? error.mensaje : null}
              ayuda={cambioMoneda ? "El límite previo está en " + presupuesto?.moneda + ". Escribe un nuevo monto en " + monedaBase + "." : undefined}
            >
              <div className="campo-monto">
                <span className="campo-monto-simbolo">{monedaBase}</span>
                <input
                  id="presupuesto-limite"
                  type="text"
                  inputMode="decimal"
                  className="monto"
                  placeholder="0,00"
                  value={monto}
                  onChange={(e) => { setMonto(limpiarEntradaMonto(e.target.value)); setError(null); }}
                  disabled={guardando}
                  autoFocus={Boolean(presupuesto)}
                />
              </div>
            </CampoFormulario>

            <CampoFormulario
              etiqueta="Umbral de aviso (%)"
              htmlFor="presupuesto-umbral"
              error={error?.campo === "umbral_porcentaje" ? error.mensaje : null}
              ayuda="Elige un porcentaje entre 1 y 99."
            >
              <input
                id="presupuesto-umbral"
                type="number"
                min={1}
                max={99}
                step={1}
                value={umbral}
                onChange={(e) => { setUmbral(e.target.value); setError(null); }}
                disabled={guardando}
              />
            </CampoFormulario>
          </>
        )}
      </form>
    </Modal>
  );
}
