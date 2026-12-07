class edu.colorado.phet.flashcommon.UpdateSimDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var askLaterButton;
   var common;
   var newMajorVersion;
   var newMinorVersion;
   var newRevision;
   var newSimAskLaterDays;
   var skipButton;
   var tabHandler;
   var tryButton;
   var window;
   function UpdateSimDialog(versionMajor, versionMinor, versionDev, versionRevision, simAskLaterDays)
   {
      super("updateSim",_level0.common.strings["get"]("NewVersionAvailable","New Version Available"));
      this.newMajorVersion = versionMajor;
      this.newMinorVersion = versionMinor;
      this.newSimAskLaterDays = simAskLaterDays;
      this.newRevision = versionRevision;
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc3_ = "";
      _loc3_ += this.common.strings["get"]("CurrentVersionIs","Your current version of {0} is {1}.",["<b>" + this.common.getSimTitle() + "</b>",this.common.getShortVersionString()]) + "\n";
      _loc3_ += this.common.strings["get"]("NewerVersionIs","A newer version {0} is available.",["(" + this.common.zeroPadVersion(versionMajor,versionMinor) + ")"]) + "\n";
      var _loc8_ = "<p align=\'center\'><font color=\'#880000\'>" + this.common.strings["get"]("NotUpdateSim","This simulation cannot be updated automatically.") + "</font></p>";
      _loc3_ += "\n";
      var _loc6_;
      if(this.common.fromFullInstallation() && this.common.updateHandler.simTimestamp + 7200 < this.common.updateHandler.installerTimestamp || this.common.getSimName() == "flash-common-strings")
      {
         _loc3_ += _loc8_;
         _loc3_ += "\n";
         _loc6_ = "To download a new installation containing the latest simulation, ";
         _loc6_ += "please visit the <a href=\'{0}\'>PhET installation page</a> for more information.";
         _loc3_ += this.common.strings["get"]("PhETInstallation",_loc6_,["asfunction:_level0.common.openExternalLink,http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "/get_phet/full_install.php"]);
         _loc3_ += "\n";
      }
      else
      {
         _loc3_ += _loc8_;
      }
      _loc3_ += "\n";
      _loc3_ += this.common.strings["get"]("UpdateOptionsAvailable","Update options are available under <i>Preferences</i>.");
      var _loc4_ = new org.aswing.JTextArea(_loc3_,0,30);
      _loc4_.setHtml(true);
      _loc4_.setEditable(false);
      _loc4_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc4_.setWordWrap(true);
      _loc4_.setWidth(200);
      _loc4_.setBackground(this.common.backgroundColor);
      _loc4_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      this.window.getContentPane().append(_loc4_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.FlowLayout());
      this.tryButton = new org.aswing.JButton(this.common.strings["get"]("TryNow","Try it now"));
      this.tryButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.tryClicked));
      this.tryButton.setForeground(org.aswing.ASColor.BLUE);
      this.tryButton.setFont(new org.aswing.ASFont(org.aswing.ASFont.DEFAULT_NAME,org.aswing.ASFont.DEFAULT_SIZE + 2,true,false,false));
      this.tryButton.setUseHandCursor(true);
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.tryButton,_loc5_);
      this.askLaterButton = new org.aswing.JButton(this.common.strings["get"]("AskLater","Ask me later"));
      this.askLaterButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.askLaterClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.askLaterButton,_loc5_);
      this.skipButton = new org.aswing.JButton(this.common.strings["get"]("PrivacySkip","Skip this update"));
      this.skipButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.skipClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.skipButton,_loc5_);
      var _loc7_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc7_.append(_loc5_);
      this.window.getContentPane().append(_loc7_);
      this.displayMe();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingButton(this.tryButton);
      this.tabHandler.addAsWingButton(this.askLaterButton);
      this.tabHandler.addAsWingButton(this.skipButton);
   }
   function askLaterClicked(src)
   {
      this.common.preferences.setSkippedRevision(0);
      this.common.preferences.setSimAskLater(this.newSimAskLaterDays);
      this.manualClose();
   }
   function skipClicked(src)
   {
      this.common.preferences.setSkippedRevision(this.newRevision);
      this.manualClose();
   }
   function tryClicked(src)
   {
      this.common.openExternalLink(this.common.simWebsiteURL());
   }
}
