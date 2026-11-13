// GruposPantalla.tsx — Pantalla "Grupos" (Entrega 6, RF-COM-01, RF-COM-02): resumen (grupos en los que participas e invitaciones
// por responder), invitaciones pendientes con Aceptar / Rechazar, las tarjetas de "Mis grupos" y el botón "Nuevo grupo".
// Antes de aceptar una invitación no se ven gastos ni balances (lo controla el servidor).
// Sin sesión invita a iniciar sesión; sin conexión muestra un mensaje claro y lo personal sigue funcionando (RNF-17).
import { useEffect, useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import AccesoCompartido from "../../componentes/comunes/AccesoCompartido";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import FormularioGrupo from "./FormularioGrupo";
import { useSesion } from "../../hooks/useSesion";
import { useGrupos } from "../../hooks/useGrupos";
import { useAmistades } from "../../hooks/useAmistades";
import { formatearFecha } from "../../utilidades/fechas";
import type { CrearGrupoPayload, InvitacionGrupoDto } from "../../tipos/grupo";
import type { ErrorApp } from "../../tipos/errores";
import "../amigos/amigos.css";
import "./grupos.css";

interface GruposPantallaProps {
  onAbrirGrupo: (grupoId: string) => void;
  onIrAMisCuentas: () => void;
}

// Dos cifras para el resumen, como en el prototipo: 2 → "02"
function dosCifras(numero: number): string {
  return numero.toString().padStart(2, "0");
}

function GruposPantalla({ onAbrirGrupo, onIrAMisCuentas }: GruposPantallaProps) {
  const { estado, usuario, sesionVencida, abrirVentana, comprobarSesion } = useSesion();
  const conSesion = estado === "activa" && usuario !== null;
  const grupos = useGrupos(conSesion);
  const amistades = useAmistades(conSesion); // amigos para invitar al crear un grupo

  const [creando, setCreando] = useState(false);
  const [respondiendo, setRespondiendo] = useState<string | null>(null);
  const [errorAccion, setErrorAccion] = useState<string | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);

  useEffect(() => {
    if (!aviso) return;
    const temporizador = window.setTimeout(() => setAviso(null), 4500);
    return () => window.clearTimeout(temporizador);
  }, [aviso]);

  async function responder(invitacion: InvitacionGrupoDto, aceptar: boolean) {
    setRespondiendo(invitacion.grupo_id);
    setErrorAccion(null);
    try {
      await grupos.responder(invitacion.grupo_id, aceptar);
      setAviso(aceptar ? `Te uniste a ${invitacion.nombre_grupo}.` : "Invitación de grupo rechazada.");
    } catch (e) {
      setErrorAccion((e as ErrorApp).mensaje);
    } finally {
      setRespondiendo(null);
    }
  }

  // Crea el grupo, invita a los elegidos y abre el detalle del grupo nuevo.
  // Si alguna invitación falló, se queda en esta pantalla para mostrar el motivo.
  async function crear(payload: CrearGrupoPayload, invitados: string[]) {
    const { grupo, erroresInvitacion } = await grupos.crear(payload, invitados);
    if (erroresInvitacion.length > 0) {
      setErrorAccion(`El grupo se creó, pero algunas invitaciones no se enviaron: ${erroresInvitacion.join(" · ")}`);
      return;
    }
    onAbrirGrupo(grupo.id);
  }

  const sinConexion = estado === "sin-conexion" || grupos.error?.campo === "servidor";

  let contenido;
  if (estado === "comprobando") {
    contenido = <p className="amigos-cargando">Comprobando tu sesión…</p>;
  } else if (sinConexion) {
    contenido = (
      <AccesoCompartido
        tipo="sin-conexion"
        titulo=""
        descripcion=""
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={estado === "sin-conexion" ? comprobarSesion : grupos.recargar}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else if (!conSesion) {
    contenido = (
      <AccesoCompartido
        tipo={sesionVencida ? "vencida" : "sin-sesion"}
        titulo="Comparte sin complicaciones"
        descripcion="Inicia sesión para crear grupos, invitar amigos y repartir gastos."
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={comprobarSesion}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else {
    const listado = grupos.listado;
    const misGrupos = listado?.grupos ?? [];
    const invitaciones = listado?.invitaciones_pendientes ?? [];

    contenido = (
      <>
        {/* "Nuevo grupo" arriba a la derecha */}
        <div className="grupos-barra">
          <button type="button" className="boton boton--primario" onClick={() => setCreando(true)}>
            <Icono nombre="mas" />
            Nuevo grupo
          </button>
        </div>

        {aviso && (
          <p className="aviso-exito" role="status">
            <Icono nombre="check" tamano={16} />
            {aviso}
          </p>
        )}
        {errorAccion && <MensajeError mensaje={errorAccion} />}
        {grupos.error && grupos.error.campo !== "sesion" && (
          <MensajeError mensaje={grupos.error.mensaje} onReintentar={grupos.recargar} />
        )}
        {grupos.cargando && !listado && <p className="amigos-cargando">Cargando tus grupos…</p>}

        {listado && (
          <>
            {/* Resumen: grupos en los que participas e invitaciones por responder */}
            <div className="grupos-resumen">
              <div className="grupos-resumen-tarjeta">
                <div>
                  <small>Grupos en los que participas</small>
                  <strong>{dosCifras(misGrupos.length)}</strong>
                  <p>Experiencias compartidas</p>
                </div>
                <span className="grupos-resumen-icono">
                  <Icono nombre="grupo" tamano={34} />
                </span>
              </div>
              <div className="grupos-resumen-tarjeta grupos-resumen-tarjeta--clara">
                <div>
                  <small>Invitaciones por responder</small>
                  <strong>{dosCifras(invitaciones.length)}</strong>
                  <p>Decide antes de acceder</p>
                </div>
                <span className="grupos-resumen-icono">
                  <Icono nombre="campana" tamano={34} />
                </span>
              </div>
            </div>

            {/* Invitaciones pendientes */}
            {invitaciones.length > 0 && (
              <section className="tarjeta tarjeta-amigos">
                <header className="tarjeta-encabezado">
                  <div>
                    <h2 className="tarjeta-encabezado-titulo">Te invitaron a un grupo</h2>
                    <p className="tarjeta-encabezado-subtitulo">Los gastos y balances se mostrarán después de aceptar.</p>
                  </div>
                </header>
                <ul className="lista-personas">
                  {invitaciones.map((invitacion) => (
                    <li key={invitacion.grupo_id} className="invitacion-grupo">
                      <span className="invitacion-grupo-icono">
                        <Icono nombre="grupo" tamano={20} />
                      </span>
                      <span className="persona-datos">
                        <strong>{invitacion.nombre_grupo}</strong>
                        <small>
                          {invitacion.moneda}
                          {invitacion.actividad ? ` · ${invitacion.actividad}` : ""}
                        </small>
                      </span>
                      <div className="invitacion-grupo-acciones">
                        <button
                          type="button"
                          className="boton boton--primario boton-chico"
                          onClick={() => responder(invitacion, true)}
                          disabled={respondiendo !== null}
                        >
                          Aceptar
                        </button>
                        <button
                          type="button"
                          className="boton boton--secundario boton-chico"
                          onClick={() => responder(invitacion, false)}
                          disabled={respondiendo !== null}
                        >
                          Rechazar
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              </section>
            )}

            {/* Mis grupos */}
            <header className="grupos-seccion">
              <h2>
                Mis grupos <span className="contador">{misGrupos.length}</span>
              </h2>
              <p>Un espacio para cada plan, viaje o actividad.</p>
            </header>

            {misGrupos.length === 0 ? (
              <section className="tarjeta">
                <EstadoVacio
                  titulo="Aún no participas en grupos"
                  descripcion="Crea uno e invita a tus amigos para comenzar."
                  accion={
                    <button type="button" className="boton boton--primario" onClick={() => setCreando(true)}>
                      Crear un grupo
                    </button>
                  }
                />
              </section>
            ) : (
              <div className="grupos-grilla">
                {misGrupos.map((grupo) => (
                  <button key={grupo.id} type="button" className="tarjeta-grupo" onClick={() => onAbrirGrupo(grupo.id)}>
                    {/* Portada azul con el ícono y la moneda del grupo */}
                    <span className="tarjeta-grupo-portada">
                      <span className="tarjeta-grupo-icono">
                        <Icono nombre="grupo" tamano={22} />
                      </span>
                      <span className="tarjeta-grupo-moneda">{grupo.moneda}</span>
                    </span>
                    <span className="tarjeta-grupo-cuerpo">
                      {grupo.actividad && <small>{grupo.actividad}</small>}
                      <strong>{grupo.nombre}</strong>
                      <span className="tarjeta-grupo-descripcion">
                        {grupo.descripcion || "Gastos compartidos en un solo lugar."}
                      </span>
                      <span className="tarjeta-grupo-pie">
                        <span>Creado el {formatearFecha(grupo.creado_en.slice(0, 10))}</span>
                        <Icono nombre="siguiente" tamano={17} />
                      </span>
                    </span>
                  </button>
                ))}
              </div>
            )}
          </>
        )}
      </>
    );
  }

  return (
    <>
      <CabeceraPagina
        titulo="Grupos"
        subtitulo="Planea juntos. Divide con precisión. Sepan siempre cuánto le corresponde a cada uno."
      />
      <div className="page-contenido">{contenido}</div>

      {creando && (
        <FormularioGrupo amigos={amistades.listado?.amigos ?? []} onCrear={crear} onCerrar={() => setCreando(false)} />
      )}
    </>
  );
}

export default GruposPantalla
