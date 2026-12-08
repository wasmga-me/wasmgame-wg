class SwimController extends Controller
{
   var accelID;
   var controlled;
   var ids;
   var slowID;
   var turnLeftID;
   var turnRightID;
   function SwimController(obj)
   {
      super(obj);
   }
   function stopAll()
   {
      clearInterval(this.accelID);
      this.accelID = null;
      clearInterval(this.turnRightID);
      this.turnRightID = null;
      clearInterval(this.turnLeftID);
      this.turnLeftID = null;
      clearInterval(this.slowID);
      this.slowID = null;
      this.controlled.stopRoll();
   }
   function enable(obj)
   {
      if(!obj.jumping)
      {
         super(obj);
      }
   }
   function onKeyDown()
   {
      super.onKeyDown();
      if(this.controlled != null)
      {
         if(Key.isDown(37))
         {
            if(this.turnLeftID == null)
            {
               clearInterval(this.turnRightID);
               this.turnLeftID = setInterval(this.controlled,"turn_left",this.controlled.get_turnSpeed());
               this.ids.push(this.turnRightID);
            }
         }
         if(Key.isDown(39))
         {
            if(this.turnRightID == null)
            {
               clearInterval(this.turnLeftID);
               this.turnRightID = setInterval(this.controlled,"turn_right",this.controlled.get_turnSpeed());
               this.ids.push(this.turnLeftID);
            }
         }
         if(Key.isDown(38))
         {
            if(this.accelID == null)
            {
               this.accelID = setInterval(this.controlled,"accelerate",100);
               this.ids.push(this.accelID);
            }
         }
         if(Key.isDown(40))
         {
            if(this.slowID == null)
            {
               this.slowID = setInterval(this.controlled,"slow_down",100);
               this.ids.push(this.slowID);
               this.controlled.slideReady = true;
            }
         }
      }
      else
      {
         trace("invalid controllable object found");
      }
   }
   function onKeyUp()
   {
      var _loc2_ = this.controlled.get_clip();
      if(this.controlled != null)
      {
         if(!Key.isDown(40))
         {
            clearInterval(this.slowID);
            this.slowID = null;
            this.controlled.stopRoll();
            this.controlled.slideReady = false;
         }
         if(!Key.isDown(37))
         {
            clearInterval(this.turnLeftID);
            this.turnLeftID = null;
         }
         if(!Key.isDown(39))
         {
            clearInterval(this.turnRightID);
            this.turnRightID = null;
         }
         if(!Key.isDown(37) && !Key.isDown(39))
         {
            this.controlled.glide();
         }
         if(!Key.isDown(38))
         {
            this.controlled.glide();
            clearInterval(this.accelID);
            this.accelID = null;
         }
      }
   }
}
