import { useRef, useState } from "react";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Icono, { type NombreIcono } from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import type { SincronizacionPersonal as EstadoPersonal } from "../../hooks/useSincronizacionPersonal";
import { esUrlGitValida } from "../../utilidades/destinoSincronizacionPersonal";
import { formatearFechaHora } from "../../utilidades/fechas";
import FormularioDestinoSincronizacion from "./FormularioDestinoSincronizacion";
import { mensajeRechazoLote } from "../../utilidades/mensajesRespaldo";
import "../sincronizacion/sincronizacion.css";

const ESTADOS = {
  listo: { titulo: "Listo para sincronizar", icono: "recargar" },
  incompleto: { titulo: "Configuración incompleta", icono: "alerta" },
  sincronizando: { titulo: "Sincronizando…", icono: "recargar" },
  "al-dia": { titulo: "Al día", icono: "check" },
  "con-rechazos": { titulo: "Completada con rechazos", icono: "alerta" },
  "sin-conexion": { titulo: "Destino inaccesible", icono: "sin-conexion" },
  credenciales: { titulo: "Credenciales rechazadas", icono: "candado" },
  error: { titulo: "No se pudo sincronizar", icono: "alerta" },
} satisfies Record<string, { titulo: string; icono: NombreIcono }>;

function SincronizacionPersonal({ sincronizacion }: { sincronizacion: EstadoPersonal }) {
  const { configuracion, errorCarga, resultado, fallo, operacion, destinoListo, cargar, guardar, sincronizar } = sincronizacion;
  const [editando, setEditando] = useState(false);
  const botonDestino = useRef<HTMLButtonElement>(null);
  const sincronizando = operacion === "sincronizando";
  const ocupado = operacion !== null || editando;

  function cerrarFormulario() {
    setEditando(false);
    window.requestAnimationFrame(() => botonDestino.current?.focus());
  }

  let contenido;
  if (errorCarga) {
    contenido = <MensajeError mensaje={errorCarga} onReintentar={cargar} />;
  } else if (!configuracion) {
    contenido = <p className="configuracion-descripcion" role="status">Cargando configuración…</p>;
  } else if (!configuracion.tipo_destino) {
    contenido = (
      <div className="tarjeta">
        <EstadoVacio
          icono={<span className="icono-suave"><Icono nombre="recargar" /></span>}
          titulo="Aún no tienes un destino configurado"
          descripcion="Puedes sincronizar tu libro personal sin iniciar sesión."
          accion={
            <button
              ref={botonDestino}
              type="button"
              className="boton boton--primario"
              onClick={() => setEditando(true)}
              disabled={ocupado}
            >
              <Icono nombre="mas" />
              Configurar sincronización
            </button>
          }
        />
      </div>
    );
  } else {
    const esGit = configuracion.tipo_destino === "GIT";
    const tipoDestino = esGit ? "Repositorio Git" : "Carpeta compartida";
    const url = configuracion.url_git ?? "";
    const direccion = esGit ? (esUrlGitValida(url) ? url : null) : configuracion.ruta_destino;
    const ultima = configuracion.ultima_sincronizacion;
    const estado = sincronizando ? "sincronizando"
      : fallo ? fallo.tipo
      : !destinoListo ? "incompleto"
      : resultado ? (resultado.rechazados ? "con-rechazos" : "al-dia")
      : "listo";
    const { titulo, icono } = ESTADOS[estado];

    contenido = (
      <>
        <div className="configuracion-sync-fila">
          <p className="configuracion-descripcion">{tipoDestino} configurado</p>
          <button
            type="button"
            className="boton boton--primario"
            onClick={sincronizar}
            disabled={ocupado || !destinoListo}
            aria-busy={sincronizando}
          >
            <Icono nombre="recargar" />
            {sincronizando ? "Sincronizando…" : "Sincronizar ahora"}
          </button>
        </div>

        <div className={`sincronizacion-estado sincronizacion-estado--${estado}`} role="status">
          <span className="sincronizacion-estado-icono"><Icono nombre={icono} tamano={28} /></span>
          <div className="sincronizacion-estado-textos">
            <small>Estado de la sincronización</small>
            <h3>{titulo}</h3>
            <p>
              Última sincronización exitosa:{" "}
              <strong>{ultima ? <time dateTime={ultima}>{formatearFechaHora(ultima)}</time> : "Aún no se ha sincronizado"}</strong>
            </p>
          </div>
        </div>

        {fallo && <MensajeError mensaje={fallo.mensaje} />}
        {!destinoListo && (
          <p className="configuracion-aviso-copia">
            <Icono nombre="alerta" tamano={16} />
            Completa el destino y guarda una contraseña de sincronización.
          </p>
        )}

        <div className="tarjeta configuracion-sync-destino">
          <div className="configuracion-sync-fila">
            <div className="configuracion-sync-ubicacion">
              <span className="icono-suave"><Icono nombre={esGit ? "git" : "carpeta"} /></span>
              <div>
                <h3 className="tarjeta-encabezado-titulo">{tipoDestino}</h3>
                <p className="configuracion-descripcion">{direccion || "Falta indicar la ubicación del destino."}</p>
              </div>
            </div>
            <button
              ref={botonDestino}
              type="button"
              className="boton boton--secundario"
              onClick={() => setEditando(true)}
              disabled={ocupado}
            >
              Editar destino
            </button>
          </div>
        </div>

        {resultado && (
          <section className="configuracion-seccion" aria-labelledby="configuracion-sync-resultado" aria-live="polite">
            <h3 id="configuracion-sync-resultado">Resultado de la última sincronización</h3>
            <dl className="sincronizacion-cifras">
              <div className="tarjeta sincronizacion-cifra">
                <dt><Icono nombre="exportar" tamano={17} /> Enviados</dt>
                <dd>{resultado.enviados}</dd>
              </div>
              <div className="tarjeta sincronizacion-cifra">
                <dt><Icono nombre="importar" tamano={17} /> Recibidos</dt>
                <dd>{resultado.recibidos}</dd>
              </div>
              <div className="tarjeta sincronizacion-cifra">
                <dt><Icono nombre="alerta" tamano={17} /> Rechazados</dt>
                <dd>{resultado.rechazados}</dd>
              </div>
            </dl>
            {resultado.motivo_rechazos.length > 0 && (
              <div className="tarjeta configuracion-sync-destino configuracion-rechazos-copia">
                <h4 className="tarjeta-encabezado-titulo">Motivos de rechazo</h4>
                <ul>
                  {resultado.motivo_rechazos.map((motivo, indice) => <li key={indice}>{mensajeRechazoLote(motivo)}</li>)}
                </ul>
              </div>
            )}
          </section>
        )}
      </>
    );
  }

  return (
    <section className="configuracion-seccion" aria-labelledby="configuracion-sync">
      <div>
        <h2 id="configuracion-sync">Sincronización personal</h2>
        <p className="configuracion-descripcion">
          Usa un repositorio Git o una carpeta compartida para mantener el mismo libro en tus dispositivos.
        </p>
      </div>
      {contenido}
      {editando && configuracion && (
        <FormularioDestinoSincronizacion configuracion={configuracion} onGuardar={guardar} onCerrar={cerrarFormulario} />
      )}
    </section>
  );
}

export default SincronizacionPersonal;
