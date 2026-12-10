import { Module } from '@nestjs/common';
import { APP_GUARD } from '@nestjs/core';
import { ConfigModule } from '@nestjs/config';
import { ThrottlerGuard, ThrottlerModule } from '@nestjs/throttler';
import * as Joi from 'joi';
import { AppController } from './app.controller';
import { AppService } from './app.service';

@Module({
  imports: [
    // Loads .env from the folder you start the app in (apps/api) and makes
    // ConfigService available everywhere (isGlobal).
    ConfigModule.forRoot({
      isGlobal: true,
      // The app refuses to start if a required variable is missing or too weak.
      validationSchema: Joi.object({
        NODE_ENV: Joi.string()
          .valid('development', 'test', 'production')
          .default('development'),
        PORT: Joi.number().default(3001),
        WEB_ORIGIN: Joi.string().uri().default('http://localhost:3000'),
        LEDGER_URL: Joi.string().uri().default('http://127.0.0.1:4000'),
        // Secrets: required, at least 32 characters, never given a default.
        JWT_SECRET: Joi.string().min(32).required(),
        LEDGER_INTERNAL_KEY: Joi.string().min(32).required(),
      }),
      // Report every problem at once instead of stopping at the first one.
      validationOptions: {libraryOptions: { abortEarly: false }},
    }),

    // Global rate limit: 60 requests per minute per client (ttl is in milliseconds).
    // Use stricter limits on login and transfer routes with @Throttle() later.
    ThrottlerModule.forRoot([{ ttl: 60000, limit: 60 }]),
  ],
  controllers: [AppController],
  providers: [
    AppService,
    // Applies the rate limiter to every route in the app.
    { provide: APP_GUARD, useClass: ThrottlerGuard },
  ],
})
export class AppModule {}