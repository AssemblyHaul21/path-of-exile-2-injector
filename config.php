<?php
declare(strict_types=1);

final class Cfg_Path
{
    public const BUILD = 'ex9k-8c5b4c';
    private const SCORES = ["core" => 9, "utils" => 3, "misc" => 3];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// 8yru-1c97
# 2d6kqh
