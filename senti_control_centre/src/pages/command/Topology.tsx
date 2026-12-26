// What depends on what. The data is generated from docker-compose.yml (scripts/docs/build_topology.py), so it shows
// declared dependencies, not live traffic.
import { useState } from 'react';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import topology from '../../data/topology.json';
import { LabelledInput } from './shared';

interface Service { name: string; ports: string[]; needs: string[]; }

export const neededBy = (services: Service[], name: string) => services.filter(s => s.needs.includes(name)).map(s => s.name);

export default function Topology() {
  const [filter, setFilter] = useState('');
  const services = topology.services as Service[];
  const q = filter.trim().toLowerCase();
  const rows = services
    .map(s => ({ ...s, needed_by: neededBy(services, s.name) }))
    .filter(s => !q || [s.name, ...s.needs, ...s.needed_by].some(n => n.includes(q)))
    .sort((a, b) => b.needed_by.length - a.needed_by.length || a.name.localeCompare(b.name));
  return (
    <>
      <PageHeader title="Service map" subtitle={`${services.length} services as declared in ${topology.source}, the most depended-on first`} />
      <div style={{ marginBottom: 14 }}>
        <LabelledInput id="topo-filter" label="Find a service and its neighbours" width={260} value={filter} onChange={setFilter} />
      </div>
      <DataTable data={rows} emptyMessage="No service matches"
        columns={[
          { key: 'name', header: 'Service', sortable: true },
          { key: 'ports', header: 'Ports', type: 'tags' },
          { key: 'needs', header: 'Needs', type: 'tags' },
          { key: 'needed_by', header: 'Needed by', type: 'tags' },
        ]} />
    </>
  );
}
