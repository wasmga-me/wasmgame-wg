class edu.colorado.phet.flashcommon.PrivacyDialog
{
   var backgroundMC;
   var canceled;
   var common;
   var textArea;
   function PrivacyDialog()
   {
      this.common = _level0.common;
      _level0.privacyDialog = this;
      org.aswing.ASWingUtils.getRootMovieClip();
      this.canceled = false;
      this.backgroundMC = _root.createEmptyMovieClip("backgroundMC",_root.getNextHighestDepth() + 25467);
      this.backgroundMC.beginFill(_level0.bgColor,50);
      this.backgroundMC.moveTo(-5000,-5000);
      this.backgroundMC.lineTo(5000,-5000);
      this.backgroundMC.lineTo(5000,5000);
      this.backgroundMC.lineTo(-5000,5000);
      this.backgroundMC.endFill();
      this.backgroundMC.useHandCursor = false;
      this.backgroundMC.onRelease = function()
      {
      };
      var _loc3_ = new org.aswing.JFrame(_level0,this.common.strings["get"]("SoftwareAgreement","Software Agreement"));
      _loc3_.setClosable(false);
      _loc3_.setResizable(false);
      _level0.privacyWindow = _loc3_;
      _loc3_.setBackground(this.common.backgroundColor);
      _loc3_.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc5_ = "";
      var _loc4_ = "";
      _loc4_ += "In all PhET simulations, we collect a minimal amount of anonymous <a href=\'{0}\'>information</a> ";
      _loc4_ += "each time the simulation starts (e.g., simulation version, operating system). ";
      _loc4_ += "You can disable the sending of this information at any time via the Preferences button.";
      _loc5_ += this.common.strings["get"]("PrivacyMessage1",_loc4_,["asfunction:_level0.privacyDialog.infoClicked,"]);
      _loc5_ += "\n\n";
      _loc4_ = "By clicking \"Agree and Continue\", you agree to PhET\'s Software Agreement, ";
      _loc4_ = "including our privacy policy, for this and every PhET simulation you run. ";
      _loc4_ = "(For details, <a href=\'{0}\'>click here</a>).";
      _loc5_ += this.common.strings["get"]("PrivacyMessage2",_loc4_,["asfunction:_level0.privacyDialog.detailsClicked,"]);
      var _loc6_ = new TextField.StyleSheet();
      _loc6_.parseCSS("a:link{color:#0000FF;font-weight:bold;}" + "a:visited{color:#0000FF;font-weight:bold;}" + "a:hover{color:#0000FF;text-decoration:underline;font-weight:bold;}" + "a:active{color:#0000FF;font-weight:bold;}");
      this.textArea = new org.aswing.JTextArea(_loc5_,0,30);
      this.textArea.setHtml(true);
      this.textArea.setEditable(false);
      this.textArea.setCSS(_loc6_);
      this.textArea.setWordWrap(true);
      this.textArea.setWidth(300);
      this.textArea.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,0,5)));
      this.textArea.setBackground(this.common.backgroundColor);
      _loc3_.getContentPane().append(this.textArea);
      _loc3_.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc7_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      var _loc8_ = new org.aswing.JButton(this.common.strings["get"]("AcceptContinue","Accept and Continue"));
      _loc8_.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.continueClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(_loc8_,_loc7_);
      _loc3_.getContentPane().append(_loc7_);
      _loc3_.getContentPane().append(new org.aswing.JSpacer(5,5));
      _loc3_.setSize(_loc3_.getPreferredSize());
      _loc3_.setLocation((Stage.width - _loc3_.getWidth()) / 2,(Stage.height - _loc3_.getHeight()) / 2);
      _loc3_.show();
      Key.addListener(this);
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function continueClicked(src)
   {
      this.common.preferences.agreeToPrivacy();
      _level0.privacyWindow.setVisible(false);
      this.backgroundMC.clear();
      this.backgroundMC.removeMovieClip();
      this.common.postAgreement();
   }
   function infoClicked()
   {
      edu.colorado.phet.flashcommon.CommonDialog.openStatisticsDetailsDialog();
   }
   function detailsClicked()
   {
      edu.colorado.phet.flashcommon.CommonDialog.openAgreementDialog();
   }
   function onKeyDown()
   {
      if(Key.getCode() == 32 || Key.getCode() == 13)
      {
         this.continueClicked(null);
         Key.removeListener(this);
      }
   }
}
