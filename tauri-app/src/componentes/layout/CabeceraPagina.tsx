// CabeceraPagina.tsx — Franja blanca superior de cada pantalla: título, subtítulo opcional, distintivo "Datos solo en este dispositivo" y el usuario local (sin cuenta registrada, RF-SOC-03).
import Icono from "../comunes/Icono";

interface CabeceraPaginaProps {
  titulo: string;
  subtitulo?: string;
}

function CabeceraPagina({ titulo, subtitulo }: CabeceraPaginaProps) {
  return (
    <header className="cabecera">
      <div className="cabecera-titulos">
        <h1>{titulo}</h1>
        {subtitulo && <p className="cabecera-subtitulo">{subtitulo}</p>}
      </div>

      <div className="cabecera-extras">
        <span className="cabecera-distintivo">
          <Icono nombre="candado" tamano={14} />
          Datos solo en este dispositivo
        </span>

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
