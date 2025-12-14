Game is inspired by BSD robots.

It consists of following entities:

* robots
* player
* bullets
* garbage pile

Garbage occurs when robots die.

Systems (`|` shows dependency in sequential chain):

Preupdate:
    bullet.move_bullet      -- move bullet
    enemy.spawn             -- spawn enemies 
    | enemy.time_tick       -- update movement timer
    | enemy.move            -- move if need
    | enemy.collide         -- collide
    player.tick_timers      -- update timers for movement/shooting
Update:
    player.move             -- move if need
    | player.shoot          -- check if firing bullet
    camera.scale            -- update camera scale during window resize
    | camera.move           -- center camera around player
PostUpdate:
    despawn_scheduled_entities -- 

bulllet.move_bullet and enemy.collide are not synched.
Bullet moves faster than robot, so techncally enemy can survive if movement occurs in the same frame:

Imagine enemy is at (10,10), bullet at (10, 11):

```
  @      -- player at (10, 12)
  v      -- bullet at (10, 11)
  R      -- robot  at (10, 10)
```

Enemy moves to (10,11). At the  same frame movement moves to (10,10):

```
   @
   R
   V 
```

After movement occurs, `enemies_collide` starts. There are no other entities at (10, 10).

This was not written intentionally but it was left unfixed in the template intentionally:
When writing the code it's hard to imagine sync conflicts. 
Writing design doc that shows when systems run allows to see them much clearer as it's not 1 kLoC.

