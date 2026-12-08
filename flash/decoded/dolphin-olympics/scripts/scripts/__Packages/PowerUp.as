class PowerUp implements Observer
{
   var duration;
   var durationID;
   var id;
   var lifeSpan;
   var msg;
   var pUpTimer;
   var player;
   var thisClip_mc;
   var thisManager;
   function PowerUp(manager, target_mc, currentPlayer, powerUpName, powerUpNo, name, xPos, yPos)
   {
      this.player = currentPlayer;
      this.thisClip_mc = target_mc.attachMovie(powerUpName,powerUpName + powerUpNo + "_mc",target_mc.getNextHighestDepth());
      this.thisClip_mc._x = xPos;
      this.thisClip_mc._y = yPos;
      this.id = name;
      this.lifeSpan = 1000;
      this.duration = 0;
      this.durationID = setInterval(this,"checkDuration",1000);
      this.thisManager = manager;
   }
   function checkDuration()
   {
      if(this.duration >= this.lifeSpan)
      {
         this.destroy();
      }
      else
      {
         this.duration++;
      }
   }
   function destroy()
   {
      this.thisClip_mc.gotoAndPlay("fade");
      clearInterval(this.durationID);
      this.msg = "PowerUp destroyed";
      this.thisManager.removePowerUp(this);
   }
   function activate()
   {
      trace("powerup activated");
      this.player.set_vBoost(this.player.get_vBoost() + 5);
      this.pUpTimer = new Timer(2,"pUpTimer",true);
      this.pUpTimer.addObserver(this);
      clearInterval(this.durationID);
      this.thisClip_mc.gotoAndPlay("fade");
   }
   function get_clip()
   {
      return this.thisClip_mc;
   }
   function update(o, infoObj)
   {
      if(infoObj === "pUpTimer done")
      {
         this.player.set_vBoost(this.player.get_vBoost() - 5);
         if(this.player.get_vBoost() < 0)
         {
            this.player.set_vBoost(0);
         }
         this.destroy();
         delete this.pUpTimer;
      }
   }
}
