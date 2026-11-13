// AmigosPantalla.tsx — Pantalla "Amigos" (Entrega 6, RF-SOC-04, RF-SOC-05, RF-SOC-06).
// Con sesión: a la izquierda "Encontrar un amigo" (búsqueda exacta) y "Mis amistades"; a la derecha las invitaciones
// recibidas (aceptar o rechazar) y las enviadas.
// Sin sesión invita a iniciar sesión; si la sesión venció lo dice; sin conexión muestra un mensaje claro y lo personal
// sigue funcionando (RNF-17). Todo lo decide el servidor; la pantalla solo muestra y envía.
import { useEffect, useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import AccesoCompartido from "../../componentes/comunes/AccesoCompartido";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import BuscarAmigo from "./BuscarAmigo";
import ListaAmigos from "./ListaAmigos";
import InvitacionesRecibidas from "./InvitacionesRecibidas";
import InvitacionesEnviadas from "./InvitacionesEnviadas";
import { useSesion } from "../../hooks/useSesion";
import { useAmistades } from "../../hooks/useAmistades";
import "./amigos.css";

interface AmigosPantallaProps {
  onIrAMisCuentas: () => void;
}

function AmigosPantalla({ onIrAMisCuentas }: AmigosPantallaProps) {
  const { estado, usuario, sesionVencida, abrirVentana, comprobarSesion } = useSesion();
  const conSesion = estado === "activa" && usuario !== null;
  const amistades = useAmistades(conSesion);

  // Mensaje verde de la última acción (ej. "Invitación enviada…"); se borra solo a los pocos segundos
  const [aviso, setAviso] = useState<string | null>(null);
  useEffect(() => {
    if (!aviso) return;
    const temporizador = window.setTimeout(() => setAviso(null), 4500);
    return () => window.clearTimeout(temporizador);
  }, [aviso]);

  // El servidor no responde: al comprobar la sesión o al pedir el listado
  const sinConexion = estado === "sin-conexion" || amistades.error?.campo === "servidor";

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
        onReintentar={estado === "sin-conexion" ? comprobarSesion : amistades.recargar}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else if (!conSesion) {
    contenido = (
      <AccesoCompartido
        tipo={sesionVencida ? "vencida" : "sin-sesion"}
        titulo="Conecta con tus amigos"
        descripcion="Regístrate o inicia sesión para gestionar amistades y empezar a compartir gastos."
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={comprobarSesion}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else {
    const listado = amistades.listado;
    contenido = (
      <>
        {aviso && (
          <p className="aviso-exito" role="status">
            <Icono nombre="check" tamano={16} />
            {aviso}
          </p>
        )}

        {/* Otros errores al cargar (no de conexión ni de sesión) */}
        {amistades.error && amistades.error.campo !== "sesion" && (
          <MensajeError mensaje={amistades.error.mensaje} onReintentar={amistades.recargar} />
        )}

        {amistades.cargando && !listado && <p className="amigos-cargando">Cargando tus amistades…</p>}

        <div className="amigos-columnas">
          {/* Izquierda: buscar y lista de amigos */}
          <div className="amigos-columna">
            <BuscarAmigo
              miUsuario={usuario.nombre_de_usuario}
              listado={listado}
              onBuscar={amistades.buscar}
              onInvitar={amistades.invitar}
              onAviso={setAviso}
            />
            {listado && <ListaAmigos amigos={listado.amigos} onEliminar={amistades.eliminar} onAviso={setAviso} />}
          </div>

          {/* Derecha: invitaciones */}
          {listado && (
            <div className="amigos-columna">
              <InvitacionesRecibidas
                invitaciones={listado.invitaciones_recibidas}
                onResponder={amistades.responder}
                onAviso={setAviso}
              />
              <InvitacionesEnviadas invitaciones={listado.invitaciones_enviadas} />
            </div>
          )}
        </div>
      </>
    );
  }

  return (
    <>
      <CabeceraPagina
        titulo="Amigos"
        subtitulo="Encuentra a las personas con las que quieres compartir gastos. Tus finanzas personales siguen siendo privadas."
      />
      <div className="page-contenido">{contenido}</div>
    </>
  );
}

export default AmigosPantalla
