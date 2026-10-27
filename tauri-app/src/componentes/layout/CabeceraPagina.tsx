// CabeceraPagina.tsx — Franja blanca superior de cada pantalla: título, subtítulo opcional, distintivo y el usuario local
import Icono from "../comunes/Icono";

interface CabeceraPaginaProps {
  titulo: string;
  subtitulo?: string;
}

function CabeceraPagina({ titulo, subtitulo }: CabeceraPaginaProps) {
  return (
    <header className="cabecera">
      {/* Izquierda: título y subtítulo de la pantalla. */}
      <div className="cabecera-titulos">
        <h1>{titulo}</h1>
        {subtitulo && <p className="cabecera-subtitulo">{subtitulo}</p>}
      </div>
      {/* Derecha: indicadores fijos de la app. */}
      <div className="cabecera-extras">
        {/* Recuerda al usuario que todo se guarda localmente */}
        {/* <span className="cabecera-distintivo">
          <Icono nombre="candado" tamano={14} />
          Datos solo en este dispositivo
        </span> */}

        {/* Usuario local fijo, PARA ESTA ENTREGA 2 no hay registro ni inico de sesion*/}
        <div className="cabecera-usuario">
          <span className="cabecera-avatar">
            <Icono nombre="usuario" />
          </span>
          <div>
            <p className="cabecera-usuario-nombre">Usuario local</p>
            <p className="cabecera-usuario-detalle">Sin cuenta registrada</p>
          </div>
        </div>
      </div>
    </header>
  );
}

export default CabeceraPagina
