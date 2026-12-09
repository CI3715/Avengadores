import { useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useCuentas } from "../../hooks/useCuentas";
import type { FiltrosInformeMensual as Filtros, RangoInformeMensual } from "../../tipos/patrimonio";
import "./gastoPorCategoria.css";

interface Props {
  id: string;
  filtros: Filtros;
  rangoResuelto?: RangoInformeMensual;
  onConsultar: (filtros: Filtros) => void;
}

export default function FiltrosInformeMensual({ id, filtros, rangoResuelto, onConsultar }: Props) {
  const { cuentas, cargando, error, recargar } = useCuentas();
  const [edicion, setEdicion] = useState<Filtros>({});
  const desde = edicion.desde ?? filtros.desde ?? rangoResuelto?.desde ?? "";
  const hasta = edicion.hasta ?? filtros.hasta ?? rangoResuelto?.hasta ?? "";
  const cuenta = edicion.cuenta_id ?? filtros.cuenta_id ?? "";

  function consultar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    onConsultar({ desde: desde || undefined, hasta: hasta || undefined, cuenta_id: cuenta || undefined });
    setEdicion({});
  }

  return (
    <section className="tarjeta informe-gasto-filtros" aria-label="Filtros de evolución mensual">
      <form className="informe-gasto-formulario" onSubmit={consultar}>
        <CampoFormulario etiqueta="Desde" htmlFor={id + "-desde"}>
          <input id={id + "-desde"} type="date" value={desde} onChange={(evento) => setEdicion({ ...edicion, desde: evento.target.value })} />
        </CampoFormulario>
        <CampoFormulario etiqueta="Hasta" htmlFor={id + "-hasta"}>
          <input id={id + "-hasta"} type="date" value={hasta} onChange={(evento) => setEdicion({ ...edicion, hasta: evento.target.value })} />
        </CampoFormulario>
        <CampoFormulario etiqueta="Cuenta" htmlFor={id + "-cuenta"}>
          <select id={id + "-cuenta"} value={cuenta} onChange={(evento) => setEdicion({ ...edicion, cuenta_id: evento.target.value })}>
            <option value="">Todas las cuentas</option>
            {cuentas.map((item) => <option key={item.id} value={item.id}>{item.nombre} · {item.moneda}</option>)}
            {cuenta && !cuentas.some((item) => item.id === cuenta) && <option value={cuenta}>Cuenta seleccionada</option>}
          </select>
        </CampoFormulario>
        <button className="boton boton--primario">Consultar</button>
        <button type="button" className="boton boton--secundario" onClick={() => { setEdicion({}); onConsultar({}); }}>
          Restablecer filtros
        </button>
      </form>
      {cargando && cuentas.length === 0 && <p role="status">Cargando cuentas…</p>}
      {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
    </section>
  );
}
