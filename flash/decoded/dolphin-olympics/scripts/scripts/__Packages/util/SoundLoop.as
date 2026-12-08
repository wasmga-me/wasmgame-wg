class util.SoundLoop extends Sound
{
   var file;
   var onSoundComplete;
   var stoppedAt;
   function SoundLoop(linkageID)
   {
      super();
      this.file = linkageID;
      this.attachSound(linkageID);
      this.stoppedAt = 0;
      this.onSoundComplete = this.reset;
   }
   function pause()
   {
      this.stoppedAt = this.position / 1000;
      this.stop(this.file);
   }
   function resume()
   {
      this.start(this.stoppedAt,1);
      this.stoppedAt = 0;
   }
   function reset()
   {
      this.start(0,1);
   }
}
