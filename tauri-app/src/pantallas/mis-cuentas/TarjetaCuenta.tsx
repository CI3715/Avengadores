// TarjetaCuenta.tsx — Fila de una cuenta: ícono según el tipo, nombre, "Tipo · Moneda" y saldo actual. El saldo se muestra con saldo_formateado tal como lo entrega el núcleo (ej. "Bs. 1.250,50"); aquí no se calcula ni se formatea dinero.
import Icono from "../../componentes/comunes/Icono";
import { etiquetaTipoCuenta } from "./tiposCuenta";
import type { CuentaDto } from "../../tipos/cuenta";

interface TarjetaCuentaProps {
  cuenta: CuentaDto;
}

function TarjetaCuenta({ cuenta }: TarjetaCuentaProps) {
  return (
    <li className="cuenta">
      <span className="cuenta-icono">
        <Icono nombre={cuenta.tipo} />
      </span>

      <div className="cuenta-datos">
        <p className="cuenta-nombre">{cuenta.nombre}</p>
        <p className="cuenta-detalle">
          {etiquetaTipoCuenta(cuenta.tipo)} · {cuenta.moneda}
        </p>
      </div>

      <span className="cuenta-saldo monto">{cuenta.saldo_formateado}</span>
    </li>
  );
}

export default TarjetaCuenta
