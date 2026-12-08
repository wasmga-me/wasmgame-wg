class SoundMaker
{
   var adjustThrust_sound;
   var alarm_sound;
   var explode_sound;
   var fuelAlarm_sound;
   var fullThrust_sound;
   var sideThrust_sound;
   var soundOn;
   var start;
   var thrust_sound;
   function SoundMaker(soundTarget, soundTarget2)
   {
      this.soundOn = true;
      this.sideThrust_sound = new Sound(soundTarget);
      this.fuelAlarm_sound = new Sound(soundTarget);
      this.thrust_sound = new Sound(soundTarget);
      this.adjustThrust_sound = new Sound(soundTarget2);
      this.fullThrust_sound = new Sound(soundTarget);
      this.alarm_sound = new Sound(soundTarget);
      this.explode_sound = new Sound(soundTarget);
      this.sideThrust_sound.attachSound("sideThrust");
      this.fuelAlarm_sound.attachSound("fuelAlarm");
      this.thrust_sound.attachSound("thrust");
      this.adjustThrust_sound.attachSound("thrust");
      this.adjustThrust_sound.onSoundComplete = function()
      {
         this.start();
      };
      this.explode_sound.attachSound("explode");
   }
   function soundAlarm(loop)
   {
      this.playSound(this.fuelAlarm_sound,loop);
   }
   function soundThrust()
   {
      if(this.soundOn)
      {
         this.thrust_sound.start(0.1,1);
         this.thrust_sound.onSoundComplete = function()
         {
            this.start(0.1,1);
         };
      }
   }
   function soundThrustOff()
   {
      this.thrust_sound.stop();
   }
   function adjustThrustSound(loudness)
   {
      if(this.soundOn)
      {
         this.adjustThrust_sound.setVolume(loudness / 2);
         this.adjustThrust_sound.start();
      }
   }
   function adjustThrustSoundOff()
   {
      this.adjustThrust_sound.stop();
   }
   function soundSideThrust(loop)
   {
      this.playSound(this.sideThrust_sound,loop);
   }
   function soundExplosion(loop)
   {
      this.playSound(this.explode_sound,loop);
   }
   function playSound(mySound, loop)
   {
      if(this.soundOn)
      {
         mySound.start(0,loop);
      }
   }
}
