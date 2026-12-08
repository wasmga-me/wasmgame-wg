class edu.colorado.phet.flashcommon.CommonButtons
{
   var common;
   static var LOCATION_UPPER_LEFT = "upper-left";
   static var LOCATION_UPPER_RIGHT = "upper-right";
   static var LOCATION_LOWER_LEFT = "lower-left";
   static var LOCATION_LOWER_RIGHT = "lower-right";
   function CommonButtons(position)
   {
      this.common = _level0.common;
      org.aswing.ASWingUtils.getRootMovieClip();
      org.aswing.FocusManager.disableTraversal();
      var _loc2_ = new org.aswing.JWindow(_level0);
      _level0.commonWindow = _loc2_;
      _loc2_.getContentPane().setLayout(new org.aswing.FlowLayout(org.aswing.FlowLayout.LEFT,0,0));
      var _loc5_ = new org.aswing.JButton(this.common.strings["get"]("About...","About..."));
      _level0.aboutButton = _loc5_;
      _loc5_.setSize(_loc5_.getPreferredSize());
      _loc5_.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.aboutButtonClicked));
      _loc2_.getContentPane().append(_loc5_);
      var _loc4_;
      if(!this.common.fromPhetWebsite())
      {
         _loc4_ = new org.aswing.JButton(this.common.strings["get"]("Preferences","Preferences..."));
         _level0.preferencesButton = _loc4_;
         _loc4_.setSize(_loc4_.getPreferredSize());
         _loc4_.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.preferencesButtonClicked));
         _loc2_.getContentPane().append(_loc4_);
      }
      var _loc3_ = 0;
      var _loc6_ = 0;
      switch(position)
      {
         case LOCATION_UPPER_LEFT:
            _loc3_ = 0;
            _loc6_ = 0;
            break;
         case LOCATION_UPPER_RIGHT:
            _loc3_ = Stage.width - _loc2_.getContentPane().getPreferredSize().width;
            _loc6_ = 0;
            break;
         case LOCATION_LOWER_LEFT:
            _loc3_ = 0;
            _loc6_ = Stage.height - _loc2_.getContentPane().getPreferredSize().height;
            break;
         case LOCATION_LOWER_RIGHT:
            _loc3_ = Stage.width - _loc2_.getContentPane().getPreferredSize().width;
            _loc6_ = Stage.height - _loc2_.getContentPane().getPreferredSize().height;
      }
      _loc2_.setBounds(_loc3_,_loc6_,_loc2_.getContentPane().getPreferredSize().width,_loc2_.getContentPane().getPreferredSize().height);
      _loc2_.show();
      this.common.tabHandler.insertControl(_level0.aboutButton.trigger_mc,0);
      this.common.tabHandler.registerButton(_level0.aboutButton.trigger_mc);
      this.common.tabHandler.insertControl(_level0.preferencesButton.trigger_mc,1);
      this.common.tabHandler.registerButton(_level0.preferencesButton.trigger_mc);
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function aboutButtonClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openAboutDialog();
   }
   function preferencesButtonClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openPreferencesDialog();
   }
   static function padButtonAdd(button, container)
   {
      var _loc1_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      button.setMargin(new org.aswing.Insets(0,10,0,10));
      _loc1_.append(button);
      container.append(_loc1_);
   }
}
