// VentanaPerfil.tsx — Ventana "Mi perfil" (Entrega 5, flujo "Perfil"): al abrirse vuelve a pedir los datos con GET /usuarios/yo
// y muestra nombre visible, nombre de usuario, correo y fecha de alta. Desde aquí también se puede cerrar la sesión.
// Si la sesión venció mientras tanto, la ventana se cierra y aparece el aviso "Tu sesión venció, inicia sesión de nuevo".
import { useEffect, useState } from "react";
import Modal from "../../componentes/comunes/Modal";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useSesion } from "../../hooks/useSesion";
import { formatearFecha } from "../../utilidades/fechas";
import type { ErrorApp } from "../../tipos/errores";
import "./sesion.css";

interface VentanaPerfilProps {
  onCerrar: () => void;
}

function VentanaPerfil({ onCerrar }: VentanaPerfilProps) {
  const { estado, usuario, comprobarSesion, cerrarSesion } = useSesion();
  const [actualizando, setActualizando] = useState(true);
  const [cerrando, setCerrando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Al abrir, se piden los datos al servidor (GET /usuarios/yo) para mostrarlos al día
  useEffect(() => {
    comprobarSesion().finally(() => setActualizando(false));
  }, [comprobarSesion]);

  // Si la sesión ya no está activa (venció o se cerró), la ventana no tiene nada que mostrar
  useEffect(() => {
    if (!actualizando && estado === "sin-sesion") onCerrar();
  }, [actualizando, estado, onCerrar]);

  async function salir() {
    setError(null);
    setCerrando(true);
    try {
      await cerrarSesion();
      onCerrar();
    } catch (e) {
      setError((e as ErrorApp).mensaje);
      setCerrando(false);
    }
  }

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={salir} disabled={cerrando}>
        <Icono nombre="salir" tamano={16} />
        {cerrando ? "Cerrando…" : "Cerrar sesión"}
      </button>
      <button type="button" className="boton boton--primario" onClick={onCerrar} disabled={cerrando}>
        Listo
      </button>
    </>
  );

  return (
    <Modal clase="modal--sesion" etiqueta="Tu cuenta" titulo="Mi perfil" onCerrar={onCerrar} pie={pie} bloqueado={cerrando}>
      {error && <MensajeError mensaje={error} />}

      {/* Sin conexión no se pudo actualizar: se muestran los últimos datos conocidos */}
      {estado === "sin-conexion" && (
        <p className="perfil-aviso">
          <Icono nombre="alerta" tamano={15} />
          No se pudo conectar con el servidor; estos son los últimos datos conocidos.
        </p>
      )}

      {usuario ? (
        <>
          {/* Avatar grande, nombre visible y @usuario */}
          <div className="perfil-encabezado">
            <Avatar nombre={usuario.nombre_visible} tamano="grande" />
            <div>
              <p className="perfil-nombre">{usuario.nombre_visible}</p>
              <p className="perfil-usuario">@{usuario.nombre_de_usuario}</p>
            </div>
          </div>

          {/* Datos del perfil en filas */}
          <dl className="perfil-datos">
            <div>
              <dt>Nombre visible</dt>
              <dd>{usuario.nombre_visible}</dd>
            </div>
            <div>
              <dt>Nombre de usuario</dt>
              <dd>@{usuario.nombre_de_usuario}</dd>
            </div>
            <div>
              <dt>Correo</dt>
              <dd>{usuario.correo}</dd>
            </div>
            {usuario.creado_en && (
              <div>
                <dt>Miembro desde</dt>
                <dd>{formatearFecha(usuario.creado_en.slice(0, 10))}</dd>
              </div>
            )}
          </dl>

          <p className="perfil-nota">
            <Icono nombre="candado" tamano={14} />
            Tu perfil vive en el servidor. Tus cuentas, movimientos y tasas nunca salen de este dispositivo.
          </p>
        </>
      ) : (
        <p className="perfil-cargando">{actualizando ? "Cargando tu perfil…" : "No hay datos del perfil."}</p>
      )}
    </Modal>
  );
}

export default VentanaPerfil
