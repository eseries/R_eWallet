import { NestFactory } from '@nestjs/core';
import { ValidationPipe } from '@nestjs/common'; // ValidationPipe is part of @nestjs/common
import helmet from 'helmet';
import { AppModule } from './app.module';

async function bootstrap() {
  const app = await NestFactory.create(AppModule);

  // Adds protective HTTP headers (clickjacking, MIME sniffing, etc.)
  // and removes the X-Powered-By header. Register it before the routes.
  app.use(helmet());

  // Only the Next.js dashboard may call this API from a browser.
  // Never use origin: '*' on a wallet API. Set WEB_ORIGIN in .env for production.
  app.enableCors({
    origin: process.env.WEB_ORIGIN ?? 'http://localhost:3000',
    credentials: true,
  });

  // Runs on EVERY incoming request body, query string and path parameter,
  // checking it against the DTO class for that route (class-validator decorators).
  app.useGlobalPipes(
    new ValidationPipe({
      // Strip any property that has no validation decorator in the DTO.
      // Stops clients from sneaking in fields like "role" or "balance".
      whitelist: true,

      // Don't strip silently. Reject the request with a 400 error when
      // unknown properties are sent. Easier to debug and safer.
      forbidNonWhitelisted: true,

      // Convert the raw JSON into an instance of the DTO class and convert
      // primitive types where possible (e.g. a "5" path param to a number
      // when the DTO declares a number).
      transform: true,
    }),
  );

  // 3001 because Next.js uses 3000 and the Rust ledger uses 4000.
  await app.listen(process.env.PORT ?? 3001);
}
bootstrap();