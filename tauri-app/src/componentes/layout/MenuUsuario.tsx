// MenuUsuario.tsx — Usuario en la esquina derecha de la cabecera (Entrega 5, RF-SOC-02, RF-SOC-03): avatar, nombre y una línea debajo.
// Al hacer clic se abre un desplegable blanco:
//  - sin sesión: "Iniciar sesión" y "Crear cuenta" (registrarse es opcional; lo personal funciona sin cuenta)
//  - con sesión: nombre visible y @usuario, "Mi perfil" y "Cerrar sesión"
//  - sin conexión: aviso de que no se pudo comprobar la sesión, "Reintentar" y "Cerrar sesión"
// Se cierra con Escape o al hacer clic fuera. Solo presenta y avisa a useSesion; no tiene reglas de negocio.
import { useEffect, useRef, useState } from "react";
import Avatar from "../comunes/Avatar";
import Icono from "../comunes/Icono";
import { useSesion } from "../../hooks/useSesion";
import type { ErrorApp } from "../../tipos/errores";

function MenuUsuario() {
  const { estado, usuario, abrirVentana, cerrarSesion, comprobarSesion } = useSesion();
  const [abierto, setAbierto] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const contenedor = useRef<HTMLDivElement>(null);

  // Cierra el desplegable al hacer clic fuera de él o con Escape
  useEffect(() => {
    if (!abierto) return;
    function alHacerClic(evento: MouseEvent) {
      if (contenedor.current && !contenedor.current.contains(evento.target as Node)) setAbierto(false);
    }
    function alPresionarTecla(evento: KeyboardEvent) {
      if (evento.key === "Escape") setAbierto(false);
    }
    document.addEventListener("mousedown", alHacerClic);
    document.addEventListener("keydown", alPresionarTecla);
    return () => {
      document.removeEventListener("mousedown", alHacerClic);
      document.removeEventListener("keydown", alPresionarTecla);
    };
  }, [abierto]);

  const conSesion = estado === "activa" && usuario !== null;

  // Línea pequeña debajo del nombre según el estado de la sesión
  const detalle = conSesion
    ? `@${usuario.nombre_de_usuario}`
    : estado === "comprobando"
      ? "Comprobando sesión…"
      : estado === "sin-conexion"
        ? "Sin conexión con el servidor"
        : "Sin sesión";

  // Cada opción cierra el desplegable antes de actuar
  function elegir(accion: () => void) {
    setAbierto(false);
    setError(null);
    accion();
  }

  async function salir() {
    setError(null);
    try {
      await cerrarSesion();
      setAbierto(false);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    }
  }

  return (
    <div className="menu-usuario" ref={contenedor}>
      {/* Botón: avatar, nombre y detalle, con la flecha que indica que despliega opciones */}
      <button
        type="button"
        className="menu-usuario-boton"
        onClick={() => setAbierto((actual) => !actual)}
        aria-haspopup="menu"
        aria-expanded={abierto}
      >
        <Avatar nombre={conSesion ? usuario.nombre_visible : null} />
        <span className="menu-usuario-nombres">
          <strong>{conSesion ? usuario.nombre_visible : "Usuario local"}</strong>
          <small>{detalle}</small>
        </span>
        <Icono nombre="abajo" tamano={15} className="menu-usuario-flecha" />
      </button>

      {/* Desplegable blanco */}
      {abierto && (
        <div className="menu-usuario-desplegable" role="menu">
          {conSesion && (
            <>
              {/* Quién tiene la sesión iniciada */}
              <div className="menu-usuario-cabecera">
                <Avatar nombre={usuario.nombre_visible} />
                <div>
                  <strong>{usuario.nombre_visible}</strong>
                  <small>@{usuario.nombre_de_usuario}</small>
                </div>
              </div>
              <button type="button" role="menuitem" className="menu-usuario-opcion" onClick={() => elegir(() => abrirVentana("perfil"))}>
                <Icono nombre="usuario" tamano={16} />
                Mi perfil
              </button>
              <button type="button" role="menuitem" className="menu-usuario-opcion" onClick={salir}>
                <Icono nombre="salir" tamano={16} />
                Cerrar sesión
              </button>
            </>
          )}

          {estado === "sin-sesion" && (
            <>
              <p className="menu-usuario-texto">
                Tus finanzas personales funcionan sin cuenta. Inicia sesión para usar amigos y grupos.
              </p>
              <button
                type="button"
                role="menuitem"
                className="menu-usuario-opcion"
                onClick={() => elegir(() => abrirVentana("iniciar-sesion"))}
              >
                <Icono nombre="entrar" tamano={16} />
                Iniciar sesión
              </button>
              <button
                type="button"
                role="menuitem"
                className="menu-usuario-opcion"
                onClick={() => elegir(() => abrirVentana("crear-cuenta"))}
              >
                <Icono nombre="mas" tamano={16} />
                Crear cuenta
              </button>
            </>
          )}

          {estado === "sin-conexion" && (
            <>
              <p className="menu-usuario-texto">
                No pudimos comprobar tu sesión porque el servidor no responde. Tus cuentas personales siguen funcionando.
              </p>
              <button type="button" role="menuitem" className="menu-usuario-opcion" onClick={() => elegir(comprobarSesion)}>
                <Icono nombre="recargar" tamano={16} />
                Reintentar
              </button>
              <button type="button" role="menuitem" className="menu-usuario-opcion" onClick={salir}>
                <Icono nombre="salir" tamano={16} />
                Cerrar sesión
              </button>
            </>
          )}

          {estado === "comprobando" && <p className="menu-usuario-texto">Comprobando tu sesión…</p>}

          {error && <p className="menu-usuario-error">{error}</p>}
        </div>
      )}
    </div>
  );
}

export default MenuUsuario
