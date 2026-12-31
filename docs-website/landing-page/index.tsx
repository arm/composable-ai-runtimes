// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Heading from '@theme/Heading';
import Layout from '@theme/Layout';
import ThemedImage from '@theme/ThemedImage';
import type { ReactElement } from 'react';

import { homepage, services } from './_homepage';
import styles from './index.module.css';

export default function Home(): ReactElement {
  const sources = {
    light: useBaseUrl('/img/cairn-overview.svg'),
    dark: useBaseUrl('/img/cairn-overview-dark.svg'),
  };

  return (
    <Layout title={homepage.title} description={homepage.description}>
      <main className={styles.page}>
        <section className={styles.hero}>
          <div className={styles.intro}>
            <h1>{homepage.title}</h1>
            <p>{homepage.lead}</p>
            <a className={styles.example} href={homepage.example.href}>
              {homepage.example.label}
            </a>
          </div>
          <ThemedImage className={styles.scene} alt={homepage.illustration} sources={sources} />
        </section>

        <section className={styles.services} aria-labelledby="services">
          <Heading as="h2" id="services">Cairn services</Heading>
          <div className={styles.guides}>
            {services.map((service) => (
              <Link key={service.to} className={styles.guide} to={service.to}>
                <h3>{service.name}</h3>
                <p>{service.description}</p>
              </Link>
            ))}
          </div>
        </section>
      </main>
    </Layout>
  );
}
