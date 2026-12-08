class Gameobject
{
   var game;
   var hitZone_mc;
   var level;
   var moving;
   var player;
   var player_mc;
   var reactTimer;
   var reacting;
   var thisClip_mc;
   var threat_mc;
   var util;
   function Gameobject(target_mc, clip_id, clipName, xPos, yPos, p, l, g)
   {
      this.thisClip_mc = target_mc.attachMovie(clip_id,clipName + "_mc",target_mc.getNextHighestDepth());
      this.thisClip_mc._x = xPos;
      this.thisClip_mc._y = yPos;
      this.thisClip_mc.cacheAsBitmap = true;
      this.reacting = false;
      this.reactTimer = 0;
      this.util = new Util();
      this.player = p;
      this.player_mc = p.get_clip();
      this.level = l;
      this.game = g;
   }
   function move()
   {
   }
   function react()
   {
   }
   function activate()
   {
   }
   function update()
   {
      if(this.moving)
      {
         this.move();
      }
      else if(this.reacting)
      {
         this.react();
      }
      this.checkCollision();
   }
   function set_threat(t)
   {
      this.threat_mc = t;
      trace(t);
   }
   function set_hitZone(hz)
   {
      this.hitZone_mc = hz;
      trace(hz);
   }
   function checkCollision()
   {
      if(this.threat_mc.hitTest(this.player_mc))
      {
         if(this.hitZone_mc.hitTest(this.player_mc))
         {
            this.activate();
         }
         else if(!this.reacting)
         {
            this.moving = false;
            this.reacting = true;
         }
      }
   }
}
