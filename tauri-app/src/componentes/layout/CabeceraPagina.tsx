// CabeceraPagina.tsx — Franja blanca superior de cada pantalla: título y subtítulo a la izquierda; a la derecha el botón
// "Sincronizar" (Entrega 7, solo con sesión) y el menú de usuario.
// Si la sesión venció, debajo aparece el aviso "Tu sesión venció, inicia sesión de nuevo" (Entrega 5); lo personal sigue funcionando.
import Icono from "../comunes/Icono";
import MenuUsuario from "./MenuUsuario";
import BotonSincronizar from "./BotonSincronizar";
import { useSesion } from "../../hooks/useSesion";

interface CabeceraPaginaProps {
  titulo: string;
  subtitulo?: string;
}

function CabeceraPagina({ titulo, subtitulo }: CabeceraPaginaProps) {
  const { sesionVencida, abrirVentana, descartarAvisoVencida } = useSesion();

  return (
    <>
      <header className="cabecera">
        {/* Izquierda: título y subtítulo de la pantalla. */}
        <div className="cabecera-titulos">
          <h1>{titulo}</h1>
          {subtitulo && <p className="cabecera-subtitulo">{subtitulo}</p>}
        </div>
        {/* Derecha: sincronizar y el usuario (iniciar sesión, crear cuenta, mi perfil, cerrar sesión) */}
        <div className="cabecera-extras">
          <BotonSincronizar />
          <MenuUsuario />
        </div>
      </header>

      {/* Aviso de sesión vencida, con atajo para volver a entrar */}
      {sesionVencida && (
        <div className="aviso-sesion" role="status">
          <Icono nombre="alerta" tamano={16} />
          <p>
            <strong>Tu sesión venció, inicia sesión de nuevo.</strong> Tus cuentas personales siguen disponibles.
          </p>
          <button type="button" className="aviso-sesion-boton" onClick={() => abrirVentana("iniciar-sesion")}>
            Iniciar sesión
          </button>
          <button type="button" className="aviso-sesion-cerrar" onClick={descartarAvisoVencida} aria-label="Cerrar aviso">
            <Icono nombre="cerrar" tamano={14} />
          </button>
        </div>
      )}
    </>
  );
}

export default CabeceraPagina
