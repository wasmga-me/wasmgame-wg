class Hurdles extends Game
{
   var player;
   var thisClip_mc;
   var ui;
   function Hurdles(target_mc)
   {
      super(target_mc);
      this.ui = new HurdlesUI(this.thisClip_mc,this,this.player);
   }
}
