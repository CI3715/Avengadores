import { useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import FiltroOpciones from "../../componentes/comunes/FiltroOpciones";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useCuentas } from "../../hooks/useCuentas";
import { useFechaContable } from "../../hooks/useFechaContable";
import type { FiltrosInformeMensual as Filtros, RangoInformeMensual } from "../../tipos/patrimonio";
import "./gastoPorCategoria.css";

interface Props {
  id: string;
  filtros: Filtros;
  rangoResuelto?: RangoInformeMensual;
  integrado?: boolean;
  periodosRapidos?: boolean;
  onConsultar: (filtros: Filtros) => void;
}

const PERIODOS = [
  { valor: "1", etiqueta: "Este mes" },
  { valor: "3", etiqueta: "3 meses" },
  { valor: "6", etiqueta: "6 meses" },
  { valor: "12", etiqueta: "12 meses" },
  { valor: "personalizado", etiqueta: "Personalizado" },
];

function rangoRapido(periodo: string, cuenta: string, fechaContable: string): Filtros {
  // Sin fecha inicial, Rust resuelve la ventana de doce meses con su reloj contable.
  if (periodo === "12") return { cuenta_id: cuenta || undefined };
  const inicio = new Date(`${fechaContable.slice(0, 7)}-01T00:00:00Z`);
  inicio.setUTCMonth(inicio.getUTCMonth() - Number(periodo) + 1);
  return { desde: inicio.toISOString().slice(0, 10), cuenta_id: cuenta || undefined };
}

export default function FiltrosInformeMensual({
  id, filtros, rangoResuelto, integrado = false, periodosRapidos = false, onConsultar,
}: Props) {
  const { cuentas, cargando, error, recargar } = useCuentas();
  const { fechaContable } = useFechaContable();
  const [edicion, setEdicion] = useState<Filtros>({});
  const [periodo, setPeriodo] = useState("12");
  const porFechas = !periodosRapidos || periodo === "personalizado";
  const desde = edicion.desde ?? filtros.desde ?? rangoResuelto?.desde ?? "";
  const hasta = edicion.hasta ?? filtros.hasta ?? rangoResuelto?.hasta ?? "";
  const cuenta = edicion.cuenta_id ?? filtros.cuenta_id ?? "";

  function consultar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (!porFechas) return;
    onConsultar({ desde: desde || undefined, hasta: hasta || undefined, cuenta_id: cuenta || undefined });
    setEdicion({});
  }

  function cambiarPeriodo(nuevo: string) {
    setPeriodo(nuevo);
    if (nuevo !== "personalizado") {
      setEdicion({});
      onConsultar(rangoRapido(nuevo, cuenta, fechaContable));
    }
  }

  function cambiarCuenta(nueva: string) {
    if (porFechas) setEdicion({ ...edicion, cuenta_id: nueva });
    else onConsultar(rangoRapido(periodo, nueva, fechaContable));
  }

  function restablecer() {
    setEdicion({});
    setPeriodo("12");
    onConsultar({});
  }

  const claseFormulario = periodosRapidos
    ? `informe-filtros-periodos${porFechas ? " informe-filtros-periodos--personalizado" : ""}`
    : undefined;

  return (
    <section className={integrado ? undefined : "tarjeta informe-gasto-filtros"} aria-label="Filtros de evolución mensual">
      <form className={claseFormulario} onSubmit={consultar}>
        {periodosRapidos && (
          <div className="informe-periodos">
            <FiltroOpciones opciones={PERIODOS} valor={periodo} onCambiar={cambiarPeriodo} etiquetaAccesible="Período del informe" />
          </div>
        )}
        <div className="informe-gasto-formulario">
          {porFechas && (
            <>
              <CampoFormulario etiqueta="Desde" htmlFor={id + "-desde"}>
                <input id={id + "-desde"} type="date" value={desde} onChange={(evento) => setEdicion({ ...edicion, desde: evento.target.value })} />
              </CampoFormulario>
              <CampoFormulario etiqueta="Hasta" htmlFor={id + "-hasta"}>
                <input id={id + "-hasta"} type="date" value={hasta} onChange={(evento) => setEdicion({ ...edicion, hasta: evento.target.value })} />
              </CampoFormulario>
            </>
          )}
          <CampoFormulario etiqueta="Cuenta" htmlFor={id + "-cuenta"}>
            <select id={id + "-cuenta"} value={cuenta} onChange={(evento) => cambiarCuenta(evento.target.value)}>
              <option value="">Todas las cuentas</option>
              {cuentas.map((item) => <option key={item.id} value={item.id}>{item.nombre} · {item.moneda}</option>)}
              {cuenta && !cuentas.some((item) => item.id === cuenta) && <option value={cuenta}>Cuenta seleccionada</option>}
            </select>
          </CampoFormulario>
          {porFechas && (
            <>
              <button className="boton boton--primario">Consultar</button>
              <button type="button" className="boton boton--secundario" onClick={restablecer}>Restablecer filtros</button>
            </>
          )}
        </div>
      </form>
      {cargando && cuentas.length === 0 && <p role="status">Cargando cuentas…</p>}
      {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
    </section>
  );
}
