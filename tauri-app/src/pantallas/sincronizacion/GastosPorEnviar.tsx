// GastosPorEnviar.tsx — Tarjeta "Gastos pendientes de envío" de la pantalla Sincronización (Entrega 7, RNF-17, ESC-09).
// Son gastos de grupo registrados sin conexión que esperan en la cola de este dispositivo.
// Se envían en orden cuando vuelve la conexión, siempre con la misma clave, así el servidor nunca los duplica.
// Mientras tanto no cambian el balance del grupo ni tu libro: tu parte llega después, al sincronizar.
import Icono from "../../componentes/comunes/Icono";
import BandejaVacia from "./BandejaVacia";
import { formatearFecha } from "../../utilidades/fechas";
import type { GastoEnColaDto } from "../../tipos/sincronizacion";

interface GastosPorEnviarProps {
  gastos: GastoEnColaDto[]; // solo los que siguen en la cola (estado "PENDIENTE")
}

function GastosPorEnviar({ gastos }: GastosPorEnviarProps) {
  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            Gastos pendientes de envío <span className="contador">{gastos.length}</span>
          </h2>
          <p className="tarjeta-encabezado-subtitulo">Los registraste sin conexión. Se enviarán cuando vuelva la conexión.</p>
        </div>
        <span className="icono-suave">
          <Icono nombre="sin-conexion" />
        </span>
      </header>

      {gastos.length === 0 ? (
        <BandejaVacia
          titulo="Sin envíos pendientes."
          texto="Todos los gastos de grupo que registraste ya llegaron al servidor."
        />
      ) : (
        <ul className="lista-personas">
          {gastos.map((gasto) => (
            <li key={gasto.id} className="fila-bandeja fila-bandeja--por-enviar">
              <span className="fila-bandeja-icono">
                <Icono nombre="recargar" tamano={18} />
              </span>
              <span className="fila-bandeja-datos">
                <strong>
                  {gasto.nombre_grupo} · {gasto.concepto}
                </strong>
                <small>{formatearFecha(gasto.fecha)} · Aún no cambia el balance del grupo</small>
              </span>
              <strong className="fila-bandeja-monto monto">
                {gasto.monto_formateado} {gasto.moneda}
              </strong>
              <span className="etiqueta-bandeja etiqueta-bandeja--envio">Pendiente de envío</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export default GastosPorEnviar
