// PartesPendientes.tsx — Tarjeta "Partes pendientes de aplicar" de la pantalla Sincronización (Entrega 7).
// Son tus partes de gastos de grupo que ya llegaron del servidor, pero el grupo todavía no tiene una cuenta elegida.
// Nunca se pierden: se aplican solas, una sola vez, en cuanto eliges la cuenta del grupo.
// Cada fila muestra el grupo y el gasto, la fecha, tu parte con su moneda y si lleva redondeo (sin datos de otros miembros).
// "Elegir cuenta" abre el grupo; si no tienes cuentas en esa moneda, "Crear cuenta" lleva a Mis cuentas.
import Icono from "../../componentes/comunes/Icono";
import BandejaVacia from "./BandejaVacia";
import { formatearFecha } from "../../utilidades/fechas";
import type { GrupoVinculado } from "../../hooks/useBandejaSincronizacion";
import type { PartePendienteDto } from "../../tipos/sincronizacion";

interface PartesPendientesProps {
  partes: PartePendienteDto[];
  vinculos: GrupoVinculado[] | null; // null si todavía no se cargaron los grupos (o no hay conexión)
  onAbrirGrupo: (grupoId: string) => void;
  onIrAMisCuentas: () => void;
}

function PartesPendientes({ partes, vinculos, onAbrirGrupo, onIrAMisCuentas }: PartesPendientesProps) {
  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            Partes pendientes de aplicar <span className="contador">{partes.length}</span>
          </h2>
          <p className="tarjeta-encabezado-subtitulo">Ya llegaron del grupo, pero todavía no tienen una cuenta donde registrarse.</p>
        </div>
        <span className="icono-suave">
          <Icono nombre="recibo" />
        </span>
      </header>

      {partes.length === 0 ? (
        <BandejaVacia
          titulo="No hay partes sin asignar."
          texto="Si llega un gasto de un grupo que todavía no tiene cuenta elegida, lo verás aquí."
        />
      ) : (
        <ul className="lista-personas">
          {partes.map((parte) => {
            // Si ya se sabe que no tienes cuentas en la moneda del grupo, se ofrece crear una
            const vinculo = vinculos?.find((v) => v.grupo.id === parte.grupo_id);
            const sinCuentas = vinculo !== undefined && vinculo.cuentas.length === 0;
            return (
              <li key={parte.id} className="fila-bandeja">
                <span className="fila-bandeja-icono">
                  <Icono nombre="grupo" tamano={19} />
                </span>
                <span className="fila-bandeja-datos">
                  <strong>
                    {parte.nombre_grupo} · {parte.concepto}
                  </strong>
                  <small>
                    {formatearFecha(parte.fecha)} · {parte.moneda}
                    {parte.incluye_redondeo ? " · Incluye ajuste de redondeo" : ""}
                  </small>
                </span>
                <strong className="fila-bandeja-monto monto">
                  {parte.monto_formateado} {parte.moneda}
                </strong>
                <span className="etiqueta-bandeja etiqueta-bandeja--aplicar">Pendiente de aplicar</span>
                {sinCuentas ? (
                  <button type="button" className="boton boton--secundario boton-chico" onClick={onIrAMisCuentas}>
                    Crear cuenta {parte.moneda}
                  </button>
                ) : (
                  <button
                    type="button"
                    className="boton boton--secundario boton-chico"
                    onClick={() => onAbrirGrupo(parte.grupo_id)}
                  >
                    Elegir cuenta
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

export default PartesPendientes
