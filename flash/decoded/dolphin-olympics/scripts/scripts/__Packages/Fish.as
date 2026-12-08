class Fish extends Gameobject
{
   var accelerating;
   var direction;
   var maxVel;
   var moving;
   var player;
   var player_mc;
   var power;
   var reactTimer;
   var reacting;
   var set_hitZone;
   var thisClip_mc;
   var threatRange;
   var threat_mc;
   var util;
   var vx;
   var vy;
   var weight;
   function Fish(target_mc, clip_id, clipName, xPos, yPos, pw, wgt, vx, vy, tr, p, l, g)
   {
      super(target_mc,clip_id,clipName,xPos,yPos,p,l,g);
      this.power = pw;
      this.weight = wgt;
      this.set_threat(this.thisClip_mc.creature_mc.threat_mc,tr);
      this.set_hitZone(this.thisClip_mc.creature_mc.hitZone_mc);
      this.vx = vx;
      this.vy = vy;
      this.maxVel = 3.5;
      this.accelerating = true;
      if(this.util.randomNum(0,2) == 1)
      {
         this.direction = "right";
      }
      else
      {
         this.direction = "left";
      }
      this.move();
   }
   function move()
   {
      this.moving = true;
      if(this.direction == "right")
      {
         this.thisClip_mc.gotoAndPlay("moveRight");
         if(this.accelerating)
         {
            this.vx += this.power;
            if(this.vx >= this.maxVel)
            {
               this.accelerating = false;
            }
         }
         else
         {
            this.vx -= this.power;
            if(this.vx <= 0)
            {
               this.direction = "left";
               this.accelerating = true;
            }
         }
      }
      else if(this.direction == "left")
      {
         this.thisClip_mc.gotoAndPlay("moveLeft");
         if(this.accelerating)
         {
            this.vx -= this.power;
            if(this.vx <= - this.maxVel)
            {
               this.accelerating = false;
            }
         }
         else
         {
            this.vx += this.power;
            if(this.vx >= 0)
            {
               this.direction = "right";
               this.accelerating = true;
            }
         }
      }
   }
   function react()
   {
      this.thisClip_mc.stop();
      var _loc2_;
      if(this.thisClip_mc._x < this.player_mc._x)
      {
         _loc2_ = "left";
         this.thisClip_mc.gotoAndPlay("reactLeft");
      }
      else
      {
         _loc2_ = "right";
         this.thisClip_mc.gotoAndPlay("reactRight");
      }
      this.flee(this.player_mc,20,_loc2_);
   }
   function update()
   {
      super.update();
      this.thisClip_mc._x += this.vx;
      this.thisClip_mc._y += this.vy;
   }
   function flee(perp_mc, speed, direction)
   {
      if(this.thisClip_mc._x < perp_mc._x)
      {
         this.thisClip_mc._x -= speed;
      }
      else
      {
         this.thisClip_mc._x += speed;
      }
      if(this.reactTimer >= 30)
      {
         this.reactTimer = 0;
         this.move();
         this.reacting = false;
      }
      else
      {
         this.reactTimer++;
      }
   }
   function activate()
   {
      this.player.eat();
      this.thisClip_mc.removeMovieClip();
      false;
   }
   function set_threat(t_mc, newThreat)
   {
      super.set_threat(t_mc);
      this.threatRange = newThreat;
      this.threat_mc._width = this.threatRange;
      this.threat_mc._height = this.threatRange;
   }
}
