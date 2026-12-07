<?php
final class Handler
{
    public static function GET(): void
    {
        header('x-phase: seen-' . $_SERVER['REQUEST_METHOD']);
    }

    public static function POST(): void
    {
        header('x-phase: seen-' . $_SERVER['REQUEST_METHOD']);
    }
}
