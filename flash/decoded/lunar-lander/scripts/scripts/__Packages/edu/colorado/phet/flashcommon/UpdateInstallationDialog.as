class edu.colorado.phet.flashcommon.UpdateInstallationDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var askLaterButton;
   var common;
   var newInstallerAskLaterDays;
   var newInstallerTimestamp;
   var tabHandler;
   var tellMoreButton;
   var window;
   var yesButton;
   function UpdateInstallationDialog(installerTimestamp, installerAskLaterDays)
   {
      super("updateInstallation",_level0.common.strings["get"]("NewVersionAvailable","New Version Available"));
      this.newInstallerTimestamp = installerTimestamp;
      this.newInstallerAskLaterDays = installerAskLaterDays;
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc4_ = "";
      _loc4_ += this.common.strings["get"]("InstallationDated","Your PhET Offline Website Installation is dated {0}.",[edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfSeconds(this.common.getInstallerCreationTimestamp()))]) + "\n";
      _loc4_ += this.common.strings["get"]("InstallationNewer","A newer version is available, dated {0}.",[edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfSeconds(this.newInstallerTimestamp))]) + "\n";
      _loc4_ += "\n";
      _loc4_ += this.common.strings["get"]("InstallerAsk","Would you like to get the latest PhET Offline Website Installer?");
      var _loc3_ = new org.aswing.JTextArea(_loc4_,0,0);
      _loc3_.setHtml(true);
      _loc3_.setEditable(false);
      _loc3_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc3_.setWordWrap(true);
      _loc3_.setMultiline(true);
      _loc3_.setBackground(this.common.backgroundColor);
      _loc3_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      _loc3_.setWidth(350);
      this.window.getContentPane().append(_loc3_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.FlowLayout());
      this.yesButton = new org.aswing.JButton(this.common.strings["get"]("Yes!","Yes!"));
      this.yesButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.yesClicked));
      this.yesButton.setForeground(org.aswing.ASColor.BLUE);
      this.yesButton.setFont(new org.aswing.ASFont(org.aswing.ASFont.DEFAULT_NAME,org.aswing.ASFont.DEFAULT_SIZE + 2,true,false,false));
      this.yesButton.setUseHandCursor(true);
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.yesButton,_loc5_);
      this.askLaterButton = new org.aswing.JButton(this.common.strings["get"]("AskLater","Ask me later"));
      this.askLaterButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.askLaterClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.askLaterButton,_loc5_);
      this.tellMoreButton = new org.aswing.JButton(this.common.strings["get"]("TellMore","Tell me more..."));
      this.tellMoreButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.tellMoreClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.tellMoreButton,_loc5_);
      var _loc6_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc6_.append(_loc5_);
      this.window.getContentPane().append(_loc6_);
      this.displayMe();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingButton(this.yesButton);
      this.tabHandler.addAsWingButton(this.askLaterButton);
      this.tabHandler.addAsWingButton(this.tellMoreButton);
   }
   function onClose()
   {
      super.onClose();
      this.common.updateHandler.handleResponse();
   }
   function yesClicked(src)
   {
      this.common.openExternalLink("http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "/get_phet/full_install.php");
   }
   function askLaterClicked(src)
   {
      this.manualClose();
      this.common.preferences.setInstallationAskLater(this.newInstallerAskLaterDays);
      this.common.updateHandler.handleResponse();
   }
   function tellMoreClicked(src)
   {
      edu.colorado.phet.flashcommon.CommonDialog.openUpdateInstallationDetailsDialog();
   }
}
