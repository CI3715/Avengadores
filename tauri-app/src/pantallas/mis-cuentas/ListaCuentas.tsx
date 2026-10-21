// ListaCuentas.tsx — Lista de cuentas: recibe CuentaDto[] por props y renderiza una TarjetaCuenta por cada una, en el orden que entrega el núcleo.
import TarjetaCuenta from "./TarjetaCuenta";
import type { CuentaDto } from "../../tipos/cuenta";

interface ListaCuentasProps {
  cuentas: CuentaDto[];
}

function ListaCuentas({ cuentas }: ListaCuentasProps) {
  return (
    <ul className="lista-cuentas">
      {cuentas.map((cuenta) => (
        <TarjetaCuenta key={cuenta.id} cuenta={cuenta} />
      ))}
    </ul>
  );
}

export default ListaCuentas
