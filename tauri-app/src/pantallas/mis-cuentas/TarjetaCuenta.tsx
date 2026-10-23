// TarjetaCuenta.tsx — Fila de una cuenta: ícono según el tipo, nombre, "Tipo · Moneda" y saldo actual. Al hacer clic abre el detalle de la cuenta.
// El saldo se muestra con saldo_formateado tal como lo entrega el núcleo (ej. "Bs. 1.250,50"); aquí no se calcula ni se formatea dinero.
import Icono from "../../componentes/comunes/Icono";
import { etiquetaTipoCuenta } from "./tiposCuenta";
import type { CuentaDto } from "../../tipos/cuenta";

interface TarjetaCuentaProps {
  cuenta: CuentaDto;
  onAbrir: (cuentaId: string) => void; // avisa qué cuenta se eligió para ver su detalle
}

function TarjetaCuenta({ cuenta, onAbrir }: TarjetaCuentaProps) {
  return (
    <li>
      {/* Toda la fila es un botón para que se pueda abrir con clic o con el teclado */}
      <button type="button" className="cuenta" onClick={() => onAbrir(cuenta.id)}>
        <span className="cuenta-icono">
          <Icono nombre={cuenta.tipo} />
        </span>

        <span className="cuenta-datos">
          <span className="cuenta-nombre">{cuenta.nombre}</span>
          <span className="cuenta-detalle">
            {etiquetaTipoCuenta(cuenta.tipo)} · {cuenta.moneda}
          </span>
        </span>

        <span className="cuenta-saldo monto">{cuenta.saldo_formateado}</span>
        {/* Flecha que indica que la fila se puede abrir */}
        <Icono nombre="siguiente" className="cuenta-flecha" />
      </button>
    </li>
  );
}

export default TarjetaCuenta
